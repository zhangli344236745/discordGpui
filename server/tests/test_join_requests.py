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
