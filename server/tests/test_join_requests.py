from httpx import AsyncClient

from tests.conftest import add_member, register


async def test_join_approval_flow(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["join_approval"] is True

    carol_tokens = await register(client, "carol-join@example.com")
    carol = {"Authorization": f"Bearer {carol_tokens['access_token']}"}
    carol_id = (await client.get("/api/v1/users/@me", headers=carol)).json()["id"]

    joined = await client.post(f"/api/v1/discover/servers/{server_id}/join", headers=carol)
    assert joined.status_code == 200, joined.text
    assert joined.json()["pending"] is True
    request_id = joined.json()["request_id"]

    again = await client.post(f"/api/v1/discover/servers/{server_id}/join", headers=carol)
    assert again.json() == {"pending": True, "request_id": request_id}

    servers = (await client.get("/api/v1/servers", headers=carol)).json()
    assert servers == []

    from sqlalchemy import select

    from app.db import SessionLocal
    from app.models import Notification, User

    async with SessionLocal() as db:
        owner = await db.scalar(
            select(User).where(User.email == "alice@example.com")
        )
        notes = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == owner.id,
                    Notification.kind == "join_request",
                )
            )
        ).all()
        assert any(
            note.target_kind == "join_request" and note.target_id == server_id
            for note in notes
        )

    listed = await client.get(f"/api/v1/servers/{server_id}/join-requests", headers=alice)
    assert listed.status_code == 200, listed.text
    assert [row["id"] for row in listed.json()] == [request_id]
    assert listed.json()[0]["user"]["id"] == carol_id

    approved = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{request_id}/approve",
        headers=alice,
    )
    assert approved.status_code == 200, approved.text
    assert approved.json()["status"] == "approved"

    servers = (await client.get("/api/v1/servers", headers=carol)).json()
    assert any(server["id"] == server_id for server in servers)
    pending = await client.get(
        f"/api/v1/servers/{server_id}/join-requests", headers=alice
    )
    assert pending.json() == []

    dave_tokens = await register(client, "dave-join@example.com")
    dave = {"Authorization": f"Bearer {dave_tokens['access_token']}"}
    rejected = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=dave
    )
    reject_id = rejected.json()["request_id"]
    done = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{reject_id}/reject",
        headers=alice,
    )
    assert done.json()["status"] == "rejected"
    assert (await client.get("/api/v1/servers", headers=dave)).json() == []
    async with SessionLocal() as db:
        dave_user = await db.scalar(
            select(User).where(User.email == "dave-join@example.com")
        )
        rejected_note = await db.scalar(
            select(Notification).where(
                Notification.user_id == dave_user.id,
                Notification.kind == "join_request",
                Notification.title == "加入申请未通过",
            )
        )
        assert rejected_note is not None

    reapply = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=dave
    )
    assert reapply.status_code == 403

    from datetime import timedelta

    from app.db import utcnow
    from app.models import JoinRequest

    async with SessionLocal() as db:
        row = await db.get(JoinRequest, reject_id)
        row.decided_at = utcnow() - timedelta(hours=25)
        await db.commit()
    reapply = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=dave
    )
    assert reapply.json() == {"pending": True, "request_id": reject_id}

    # 普通成员不能审批
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)
    forbidden = await client.get(
        f"/api/v1/servers/{server_id}/join-requests", headers=world["bob"]
    )
    assert forbidden.status_code == 403


async def test_invite_accept_goes_through_approval(
    client: AsyncClient, world: dict
) -> None:
    from sqlalchemy import select

    from app.db import SessionLocal
    from app.models import Invite, InviteUse

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )
    invite = (
        await client.post(
            f"/api/v1/channels/{channel_id}/invites",
            headers=alice,
            json={"expiry": "1h", "max_uses": 5},
        )
    ).json()
    code = invite["code"]

    erin_tokens = await register(client, "erin-join@example.com")
    erin = {"Authorization": f"Bearer {erin_tokens['access_token']}"}
    accepted = await client.post(f"/api/v1/invites/{code}/accept", headers=erin)
    assert accepted.status_code == 200, accepted.text
    assert accepted.json()["pending"] is True
    request_id = accepted.json()["request_id"]
    assert (await client.get("/api/v1/servers", headers=erin)).json() == []

    again = await client.post(f"/api/v1/invites/{code}/accept", headers=erin)
    assert again.json()["request_id"] == request_id

    async with SessionLocal() as db:
        row = await db.get(Invite, code)
        assert row.uses == 0

    approved = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{request_id}/approve",
        headers=alice,
    )
    assert approved.status_code == 200, approved.text
    servers = (await client.get("/api/v1/servers", headers=erin)).json()
    assert any(server["id"] == server_id for server in servers)

    async with SessionLocal() as db:
        row = await db.get(Invite, code)
        assert row.uses == 1
        use = await db.scalar(
            select(InviteUse).where(
                InviteUse.invite_code == code, InviteUse.user_id != ""
            )
        )
        assert use is not None

    # 拒绝不消耗邀请次数
    frank_tokens = await register(client, "frank-join@example.com")
    frank = {"Authorization": f"Bearer {frank_tokens['access_token']}"}
    frank_req = (
        await client.post(f"/api/v1/invites/{code}/accept", headers=frank)
    ).json()["request_id"]
    await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{frank_req}/reject",
        headers=alice,
    )
    async with SessionLocal() as db:
        row = await db.get(Invite, code)
        assert row.uses == 1


async def test_join_reject_reason_and_cooldown(client: AsyncClient, world: dict) -> None:
    from datetime import timedelta

    from sqlalchemy import select

    from app.db import SessionLocal, utcnow
    from app.models import JoinRequest, Notification, User
    from tests.conftest import register

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )
    invite = (
        await client.post(
            f"/api/v1/channels/{channel_id}/invites",
            headers=alice,
            json={"expiry": "1h", "max_uses": 5},
        )
    ).json()

    grace_tokens = await register(client, "grace-join@example.com")
    grace = {"Authorization": f"Bearer {grace_tokens['access_token']}"}
    request_id = (
        await client.post(f"/api/v1/invites/{invite['code']}/accept", headers=grace)
    ).json()["request_id"]

    rejected = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{request_id}/reject",
        headers=alice,
        json={"reason": "资料不完整"},
    )
    assert rejected.status_code == 200, rejected.text
    assert rejected.json()["reject_reason"] == "资料不完整"
    assert rejected.json()["status"] == "rejected"

    rejected_page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page?status=rejected",
        headers=alice,
    )
    assert rejected_page.json()["total"] == 1
    assert rejected_page.json()["items"][0]["reject_reason"] == "资料不完整"

    async with SessionLocal() as db:
        grace_user = await db.scalar(
            select(User).where(User.email == "grace-join@example.com")
        )
        note = await db.scalar(
            select(Notification).where(
                Notification.user_id == grace_user.id,
                Notification.title == "加入申请未通过",
            )
        )
        assert note is not None and "资料不完整" in note.body

    blocked_discover = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=grace
    )
    assert blocked_discover.status_code == 403
    assert "冷却" in blocked_discover.json()["error"]["message"]

    blocked_invite = await client.post(
        f"/api/v1/invites/{invite['code']}/accept", headers=grace
    )
    assert blocked_invite.status_code == 403

    # 冷却结束后可以重新申请，并复用原记录
    async with SessionLocal() as db:
        row = await db.get(JoinRequest, request_id)
        row.decided_at = utcnow() - timedelta(hours=25)
        await db.commit()
    again = await client.post(
        f"/api/v1/invites/{invite['code']}/accept", headers=grace
    )
    assert again.status_code == 200, again.text
    assert again.json() == {"pending": True, "request_id": request_id}


async def test_batch_join_requests(client: AsyncClient, world: dict) -> None:
    from tests.conftest import register

    alice = world["alice"]
    server_id = world["server"]["id"]
    await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )

    request_ids: list[str] = []
    headers_list = []
    for name in ("batch-one", "batch-two", "batch-three"):
        tokens = await register(client, f"{name}@example.com")
        headers = {"Authorization": f"Bearer {tokens['access_token']}"}
        headers_list.append(headers)
        joined = await client.post(
            f"/api/v1/discover/servers/{server_id}/join", headers=headers
        )
        request_ids.append(joined.json()["request_id"])

    rejected = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/batch",
        headers=alice,
        json={"action": "reject", "request_ids": [request_ids[2]], "reason": "批量拒绝"},
    )
    assert rejected.status_code == 200, rejected.text
    assert rejected.json() == {"approved": 0, "rejected": 1, "skipped": 0}

    approved = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/batch",
        headers=alice,
        json={"action": "approve", "request_ids": request_ids},
    )
    assert approved.status_code == 200, approved.text
    assert approved.json() == {"approved": 2, "rejected": 0, "skipped": 1}

    for headers in headers_list[:2]:
        servers = (await client.get("/api/v1/servers", headers=headers)).json()
        assert any(server["id"] == server_id for server in servers)
    third = (await client.get("/api/v1/servers", headers=headers_list[2])).json()
    assert third == []

    again = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/batch",
        headers=alice,
        json={"action": "approve", "request_ids": request_ids},
    )
    assert again.json() == {"approved": 0, "rejected": 0, "skipped": 3}

    empty = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/batch",
        headers=alice,
        json={"action": "approve", "request_ids": []},
    )
    assert empty.status_code == 422


async def test_paginated_join_requests(client: AsyncClient, world: dict) -> None:
    from tests.conftest import register

    alice = world["alice"]
    server_id = world["server"]["id"]
    await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )
    ids: list[str] = []
    for index in range(3):
        tokens = await register(client, f"page-{index}@example.com")
        headers = {"Authorization": f"Bearer {tokens['access_token']}"}
        joined = await client.post(
            f"/api/v1/discover/servers/{server_id}/join", headers=headers
        )
        ids.append(joined.json()["request_id"])

    first = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page?limit=2", headers=alice
    )
    assert first.status_code == 200, first.text
    body = first.json()
    assert body["total"] == 3
    assert body["has_more"] is True
    assert len(body["items"]) == 2
    assert [row["id"] for row in body["items"]] == sorted(ids, reverse=True)[:2]

    cursor = body["items"][-1]["id"]
    second = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page?limit=2&before={cursor}",
        headers=alice,
    )
    body = second.json()
    assert body["has_more"] is False
    assert body["total"] == 3
    assert [row["id"] for row in body["items"]] == [sorted(ids)[0]]

    await add_member(server_id, world["bob_user"]["id"])
    denied = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=world["bob"]
    )
    assert denied.status_code == 403


async def test_join_question_and_answer(client: AsyncClient, world: dict) -> None:
    from tests.conftest import register

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True, "join_question": "  想加入的原因？  "},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["join_question"] == "想加入的原因？"

    tokens = await register(client, "question-user@example.com")
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    joined = await client.post(
        f"/api/v1/discover/servers/{server_id}/join",
        headers=headers,
        json={"answer": "  一起学习  "},
    )
    assert joined.status_code == 200, joined.text
    request_id = joined.json()["request_id"]

    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    item = page.json()["items"][0]
    assert item["question"] == "想加入的原因？"
    assert item["answer"] == "一起学习"

    again = await client.post(
        f"/api/v1/discover/servers/{server_id}/join",
        headers=headers,
        json={"answer": "补充回答"},
    )
    assert again.json()["request_id"] == request_id
    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    assert page.json()["items"][0]["answer"] == "补充回答"

    # 邀请接受同样记录问题快照（答案为空）
    invite = (
        await client.post(
            f"/api/v1/channels/{channel_id}/invites",
            headers=alice,
            json={"expiry": "1h", "max_uses": 5},
        )
    ).json()
    t2 = await register(client, "question-invite@example.com")
    h2 = {"Authorization": f"Bearer {t2['access_token']}"}
    inv = await client.post(f"/api/v1/invites/{invite['code']}/accept", headers=h2)
    assert inv.json()["pending"] is True
    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    invite_item = next(row for row in page.json()["items"] if row["id"] == inv.json()["request_id"])
    assert invite_item["question"] == "想加入的原因？"
    assert invite_item["answer"] == ""


async def test_multiple_join_questions(client: AsyncClient, world: dict) -> None:
    from tests.conftest import register

    alice = world["alice"]
    server_id = world["server"]["id"]
    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={
            "join_approval": True,
            "join_questions": ["问题一", " 问题二 ", "问题三"],
        },
    )
    assert patched.status_code == 200, patched.text
    body = patched.json()
    assert body["join_questions"] == ["问题一", "问题二", "问题三"]
    assert body["join_question"] == "问题一"

    too_many = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_questions": ["a", "b", "c", "d"]},
    )
    assert too_many.status_code == 422
    blank = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_questions": ["ok", "  "]},
    )
    assert blank.status_code == 400

    tokens = await register(client, "multi-question@example.com")
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    joined = await client.post(
        f"/api/v1/discover/servers/{server_id}/join",
        headers=headers,
        json={"answers": ["答一", " 答二 ", ""]},
    )
    assert joined.status_code == 200, joined.text
    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    item = page.json()["items"][0]
    assert item["questions"] == ["问题一", "问题二", "问题三"]
    assert item["answers"] == ["答一", "答二", ""]
    assert item["question"] == "问题一"
    assert item["answer"] == "答一"

    too_many_answers = await client.post(
        f"/api/v1/discover/servers/{server_id}/join",
        headers=headers,
        json={"answers": ["1", "2", "3", "4"]},
    )
    assert too_many_answers.status_code == 422

    again = await client.post(
        f"/api/v1/discover/servers/{server_id}/join",
        headers=headers,
        json={"answers": ["新答一", "新答二", "新答三"]},
    )
    assert again.json() == {"pending": True, "request_id": joined.json()["request_id"]}
    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    refreshed = next(
        row for row in page.json()["items"] if row["id"] == joined.json()["request_id"]
    )
    assert refreshed["answers"] == ["新答一", "新答二", "新答三"]

    invite = await client.post(
        f"/api/v1/channels/{world['channel']['id']}/invites",
        headers=alice,
        json={"expiry": "1h", "max_uses": 5},
    )
    assert invite.status_code in (200, 201), invite.text
    invitee = await register(client, "multi-invitee@example.com")
    invitee_headers = {"Authorization": f"Bearer {invitee['access_token']}"}
    accepted = await client.post(
        f"/api/v1/invites/{invite.json()['code']}/accept", headers=invitee_headers
    )
    assert accepted.status_code == 200, accepted.text
    invitee_id = (await client.get("/api/v1/users/@me", headers=invitee_headers)).json()["id"]
    page = await client.get(
        f"/api/v1/servers/{server_id}/join-requests/page", headers=alice
    )
    invited = next(row for row in page.json()["items"] if row["user"]["id"] == invitee_id)
    assert invited["questions"] == ["问题一", "问题二", "问题三"]
    assert invited["answers"] == ["", "", ""]

    cleared = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_questions": []},
    )
    assert cleared.json()["join_questions"] == []
    assert cleared.json()["join_question"] == ""

    legacy = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_question": "旧版问题"},
    )
    assert legacy.json()["join_questions"] == ["旧版问题"]
