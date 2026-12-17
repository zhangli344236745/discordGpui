from datetime import UTC, datetime, timedelta

from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal
from app.models import GroupCallInvite, Notification
from app.services.calls import expire_group_call_invites
from tests.conftest import me, register


async def _user(client: AsyncClient, email: str) -> tuple[dict, dict]:
    tokens = await register(client, email)
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    return headers, await me(client, headers)


async def test_group_dm_create_message_read(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "group-alice@example.com")
    bob, bob_me = await _user(client, "group-bob@example.com")
    carol, carol_me = await _user(client, "group-carol@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "周末小队", "member_ids": [bob_me["id"], carol_me["id"]]},
    )
    assert created.status_code == 201, created.text
    group = created.json()
    assert group["name"] == "周末小队"
    assert {m["id"] for m in group["members"]} == {alice_me["id"], bob_me["id"], carol_me["id"]}
    group_id = group["id"]

    for headers in (alice, bob, carol):
        listed = await client.get("/api/v1/group-dms", headers=headers)
        assert listed.status_code == 200
        assert [item["id"] for item in listed.json()] == [group_id]

    sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "周六见", "client_nonce": "g-1"},
    )
    assert sent.status_code == 201, sent.text
    message = sent.json()
    assert message["author"]["id"] == alice_me["id"]
    assert message["client_nonce"] == "g-1"

    retry = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "周六见", "client_nonce": "g-1"},
    )
    assert retry.json()["id"] == message["id"]

    history = await client.get(f"/api/v1/group-dms/{group_id}/messages", headers=bob)
    assert [item["id"] for item in history.json()["items"]] == [message["id"]]

    bob_list = await client.get("/api/v1/group-dms", headers=bob)
    assert bob_list.json()[0]["unread"] == 1
    alice_list = await client.get("/api/v1/group-dms", headers=alice)
    assert alice_list.json()[0]["unread"] == 0

    read = await client.post(f"/api/v1/group-dms/{group_id}/read", headers=bob, json={})
    assert read.status_code == 204
    assert (await client.get("/api/v1/group-dms", headers=bob)).json()[0]["unread"] == 0

    typing = await client.post(f"/api/v1/group-dms/{group_id}/typing", headers=bob)
    assert typing.status_code == 202


async def test_group_dm_membership_required(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "group-owner@example.com")
    bob, bob_me = await _user(client, "group-member@example.com")
    stranger, _ = await _user(client, "group-stranger@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    assert created.json()["name"].endswith("的群聊")

    denied = await client.get(f"/api/v1/group-dms/{group_id}/messages", headers=stranger)
    assert denied.status_code == 404
    denied_send = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=stranger,
        json={"content": "hi"},
    )
    assert denied_send.status_code == 404

    invalid = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"member_ids": ["not-a-user"]},
    )
    assert invalid.status_code == 400


async def test_group_dm_members_rename_and_attachment(client: AsyncClient) -> None:
    import io

    from PIL import Image

    alice, alice_me = await _user(client, "group2-owner@example.com")
    bob, bob_me = await _user(client, "group2-bob@example.com")
    carol, carol_me = await _user(client, "group2-carol@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "旧名字", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]

    renamed = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=alice, json={"name": "新名字"}
    )
    assert renamed.status_code == 200, renamed.text
    assert renamed.json()["name"] == "新名字"

    denied = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "越权"}
    )
    assert denied.status_code == 404

    added = await client.post(
        f"/api/v1/group-dms/{group_id}/members",
        headers=bob,
        json={"user_ids": [carol_me["id"]]},
    )
    assert added.status_code == 201, added.text
    assert {m["id"] for m in added.json()["members"]} == {
        alice_me["id"],
        bob_me["id"],
        carol_me["id"],
    }

    left = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{carol_me['id']}", headers=carol
    )
    assert left.status_code == 204
    listed = await client.get("/api/v1/group-dms", headers=carol)
    assert listed.json() == []

    image = Image.new("RGB", (32, 32), (200, 80, 20))
    buffer = io.BytesIO()
    image.save(buffer, format="PNG")
    data = buffer.getvalue()
    init = await client.post(
        "/api/v1/uploads",
        headers=alice,
        json={"filename": "group.png", "size": len(data), "mime": "image/png"},
    )
    file_id = init.json()["file_id"]
    put = await client.put(init.json()["upload_url"], headers=alice, content=data)
    assert put.status_code == 204

    sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "", "attachment_ids": [file_id]},
    )
    assert sent.status_code == 201, sent.text
    assert sent.json()["type"] == "attachment"
    assert sent.json()["attachments"][0]["filename"] == "group.png"


async def test_group_message_edit_delete_and_reactions(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "group3-alice@example.com")
    bob, bob_me = await _user(client, "group3-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "操作测试", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "原文"},
    )
    message_id = sent.json()["id"]

    edited = await client.patch(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}",
        headers=alice,
        json={"content": "改后"},
    )
    assert edited.status_code == 200, edited.text
    assert edited.json()["content"] == "改后"
    assert edited.json()["edited_at"] is not None

    denied = await client.patch(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}",
        headers=bob,
        json={"content": "越权"},
    )
    assert denied.status_code == 404

    react = await client.post(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}/reactions",
        headers=bob,
        json={"emoji": "👍"},
    )
    assert react.status_code == 204
    listed = await client.get(
        f"/api/v1/group-dms/{group_id}/messages", headers=alice
    )
    reactions = listed.json()["items"][0]["reactions"]
    assert reactions == [{"emoji": "👍", "count": 1, "me": False}]
    bob_view = await client.get(
        f"/api/v1/group-dms/{group_id}/messages", headers=bob
    )
    assert bob_view.json()["items"][0]["reactions"][0]["me"] is True

    unreact = await client.delete(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}/reactions/👍",
        headers=bob,
    )
    assert unreact.status_code == 204

    deleted = await client.delete(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}", headers=alice
    )
    assert deleted.status_code == 204
    history = await client.get(f"/api/v1/group-dms/{group_id}/messages", headers=alice)
    assert history.json()["items"] == []
    _ = alice_me


async def test_group_notification_and_summary(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "group4-alice@example.com")
    bob, bob_me = await _user(client, "group4-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "通知群", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "开会了"},
    )
    assert sent.status_code == 201

    notifications = (await client.get("/api/v1/notifications", headers=bob)).json()
    items = notifications.get("items", notifications)
    group_items = [
        item for item in items if item.get("target_kind") == "group" and item.get("target_id") == group_id
    ]
    assert group_items, items
    assert "开会了" in group_items[0]["body"]

    summary = await client.get(f"/api/v1/group-dms/{group_id}", headers=bob)
    assert summary.status_code == 200
    assert summary.json()["unread"] == 1

    await client.post(f"/api/v1/group-dms/{group_id}/read", headers=bob, json={})
    summary = await client.get(f"/api/v1/group-dms/{group_id}", headers=bob)
    assert summary.json()["unread"] == 0
    _ = (alice_me, bob)


async def test_group_call_join_leave_end(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupcall-alice@example.com")
    bob, bob_me = await _user(client, "groupcall-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "通话群", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]

    empty = await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)
    assert empty.json()["call"] is None

    started = await client.post(
        f"/api/v1/group-dms/{group_id}/call", headers=alice, json={"kind": "voice"}
    )
    assert started.status_code == 200, started.text
    body = started.json()
    assert body["call"]["kind"] == "voice"
    assert [p["id"] for p in body["call"]["participants"]] == [alice_me["id"]]
    assert body["token"] and body["url"]

    joined = await client.post(
        f"/api/v1/group-dms/{group_id}/call/join", headers=bob
    )
    assert joined.status_code == 200, joined.text
    assert {p["id"] for p in joined.json()["call"]["participants"]} == {
        alice_me["id"],
        bob_me["id"],
    }

    left = await client.post(
        f"/api/v1/group-dms/{group_id}/call/leave", headers=bob
    )
    assert left.status_code == 200
    assert [p["id"] for p in left.json()["call"]["participants"]] == [alice_me["id"]]

    denied = await client.post(f"/api/v1/group-dms/{group_id}/call/end", headers=bob)
    assert denied.status_code == 404

    ended = await client.post(f"/api/v1/group-dms/{group_id}/call/end", headers=alice)
    assert ended.status_code == 200
    assert ended.json()["call"]["state"] == "ended"
    assert (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)).json()["call"] is None
    messages = await client.get(f"/api/v1/group-dms/{group_id}/messages", headers=alice)
    assert messages.status_code == 200, messages.text
    summaries = [item for item in messages.json()["items"] if item["type"] == "call"]
    assert len(summaries) == 1
    assert summaries[0]["payload"]["kind"] == "voice"
    assert {p["id"] for p in summaries[0]["payload"]["participants"]} == {
        alice_me["id"],
        bob_me["id"],
    }
    assert all(
        p["duration_secs"] >= 0 for p in summaries[0]["payload"]["participants"]
    )
    _ = bob


async def test_group_call_invite_timeout_notifies(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupinvite-alice@example.com")
    bob, bob_me = await _user(client, "groupinvite-bob@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "超时小队", "member_ids": [bob_me["id"]]},
    )
    assert created.status_code == 201, created.text
    group_id = created.json()["id"]
    started = await client.post(
        f"/api/v1/group-dms/{group_id}/call",
        headers=alice,
        json={"kind": "voice"},
    )
    assert started.status_code == 200, started.text
    call_id = started.json()["call"]["id"]

    async with SessionLocal() as db:
        invite = await db.get(GroupCallInvite, (call_id, bob_me["id"]))
        assert invite is not None and invite.state == "pending"
        invite.created_at = datetime.now(UTC) - timedelta(seconds=61)
        await db.commit()

    assert await expire_group_call_invites() == 1
    assert await expire_group_call_invites() == 0

    async with SessionLocal() as db:
        invite = await db.get(GroupCallInvite, (call_id, bob_me["id"]))
        assert invite is not None and invite.state == "timeout"
        notice = await db.scalar(
            select(Notification).where(
                Notification.user_id == bob_me["id"],
                Notification.kind == "call",
            )
        )
    assert notice is not None
    assert notice.title == "未接群组通话"
    assert "超时小队" in notice.body


async def test_group_call_mute_and_remove_participant(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupcall2-alice@example.com")
    bob, bob_me = await _user(client, "groupcall2-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "管理通话", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    await client.post(
        f"/api/v1/group-dms/{group_id}/call", headers=alice, json={"kind": "voice"}
    )
    await client.post(f"/api/v1/group-dms/{group_id}/call/join", headers=bob)

    muted = await client.patch(
        f"/api/v1/group-dms/{group_id}/call/participants/{bob_me['id']}",
        headers=alice,
        json={"muted": True},
    )
    assert muted.status_code == 204, muted.text
    current = (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=bob)).json()[
        "call"
    ]
    bob_state = next(p for p in current["participants"] if p["id"] == bob_me["id"])
    assert bob_state["muted"] is True

    denied = await client.patch(
        f"/api/v1/group-dms/{group_id}/call/participants/{alice_me['id']}",
        headers=bob,
        json={"muted": True},
    )
    assert denied.status_code == 404

    removed = await client.delete(
        f"/api/v1/group-dms/{group_id}/call/participants/{bob_me['id']}",
        headers=alice,
    )
    assert removed.status_code == 204
    after = (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)).json()[
        "call"
    ]
    assert [p["id"] for p in after["participants"]] == [alice_me["id"]]


async def test_group_call_invite_decline_and_accept(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupinvite-alice@example.com")
    bob, bob_me = await _user(client, "groupinvite-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "邀请记录", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    await client.post(
        f"/api/v1/group-dms/{group_id}/call", headers=alice, json={"kind": "voice"}
    )

    current = (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)).json()[
        "call"
    ]
    invites = {invite["id"]: invite["state"] for invite in current["invites"]}
    assert invites == {bob_me["id"]: "pending"}

    declined = await client.post(
        f"/api/v1/group-dms/{group_id}/call/decline",
        headers=bob,
        json={"reason": "timeout"},
    )
    assert declined.status_code == 200, declined.text
    invites = {
        invite["id"]: invite["state"]
        for invite in declined.json()["call"]["invites"]
    }
    assert invites[bob_me["id"]] == "timeout"

    joined = await client.post(f"/api/v1/group-dms/{group_id}/call/join", headers=bob)
    assert joined.status_code == 200, joined.text
    invites = {
        invite["id"]: invite["state"] for invite in joined.json()["call"]["invites"]
    }
    assert invites[bob_me["id"]] == "accepted"
    assert [p["id"] for p in joined.json()["call"]["participants"]] == [
        alice_me["id"],
        bob_me["id"],
    ]


async def test_group_message_edit_history(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupedit-alice@example.com")
    bob, bob_me = await _user(client, "groupedit-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "编辑历史", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=alice,
        json={"content": "第一版"},
    )
    message_id = sent.json()["id"]

    empty = await client.get(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}/edits", headers=bob
    )
    assert empty.status_code == 200
    assert empty.json() == []

    for content in ("第二版", "第三版"):
        edited = await client.patch(
            f"/api/v1/group-dms/{group_id}/messages/{message_id}",
            headers=alice,
            json={"content": content},
        )
        assert edited.status_code == 200, edited.text
        assert edited.json()["edited_at"] is not None

    edits = await client.get(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}/edits", headers=bob
    )
    assert edits.status_code == 200
    assert [row["content"] for row in edits.json()] == ["第二版", "第一版"]
    assert {row["edited_by"] for row in edits.json()} == {alice_me["id"]}

    stranger, _ = await _user(client, "groupedit-stranger@example.com")
    denied = await client.get(
        f"/api/v1/group-dms/{group_id}/messages/{message_id}/edits", headers=stranger
    )
    assert denied.status_code == 404


async def test_group_call_media_state(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupmedia-alice@example.com")
    bob, bob_me = await _user(client, "groupmedia-bob@example.com")

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "通话状态", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    await client.post(
        f"/api/v1/group-dms/{group_id}/call", headers=alice, json={"kind": "video"}
    )

    early = await client.patch(
        f"/api/v1/group-dms/{group_id}/call/state",
        headers=bob,
        json={"mic": False, "camera": True, "screen": True},
    )
    assert early.status_code == 404

    await client.post(f"/api/v1/group-dms/{group_id}/call/join", headers=bob)
    updated = await client.patch(
        f"/api/v1/group-dms/{group_id}/call/state",
        headers=bob,
        json={"mic": False, "camera": True, "screen": True, "deaf": True},
    )
    assert updated.status_code == 204, updated.text

    call = (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)).json()[
        "call"
    ]
    bob_state = next(p for p in call["participants"] if p["id"] == bob_me["id"])
    assert bob_state["mic_on"] is False
    assert bob_state["camera_on"] is True
    assert bob_state["screen_on"] is True
    assert bob_state["deaf"] is True
    alice_state = next(p for p in call["participants"] if p["id"] == alice_me["id"])
    assert alice_state["mic_on"] is True
    assert alice_state["camera_on"] is False
    assert alice_state["screen_on"] is False
    assert alice_state["deaf"] is False

    undeafened = await client.patch(
        f"/api/v1/group-dms/{group_id}/call/state",
        headers=bob,
        json={"mic": True, "camera": False, "screen": False, "deaf": False},
    )
    assert undeafened.status_code == 204, undeafened.text
    call = (await client.get(f"/api/v1/group-dms/{group_id}/call", headers=alice)).json()[
        "call"
    ]
    bob_state = next(p for p in call["participants"] if p["id"] == bob_me["id"])
    assert bob_state["deaf"] is False
    assert bob_state["mic_on"] is True


async def test_group_history_batches_message_queries(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "groupbatch-alice@example.com")
    bob, bob_me = await _user(client, "groupbatch-bob@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "批量查询", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    from app.services import ratelimit

    for index in range(20):
        ratelimit.reset()
        sent = await client.post(
            f"/api/v1/group-dms/{group_id}/messages",
            headers=alice,
            json={"content": f"消息 {index}"},
        )
        assert sent.status_code == 201, sent.text

    from sqlalchemy import event

    from app.db import engine

    statements: list[str] = []

    def record(_conn, _cursor, statement, _parameters, _context, _many):  # noqa: ANN001
        statements.append(statement)

    event.listen(engine.sync_engine, "before_cursor_execute", record)
    try:
        history = await client.get(
            f"/api/v1/group-dms/{group_id}/messages", headers=bob
        )
    finally:
        event.remove(engine.sync_engine, "before_cursor_execute", record)

    assert history.status_code == 200, history.text
    assert len(history.json()["items"]) == 20
    selects = [statement for statement in statements if statement.lstrip().upper().startswith("SELECT")]
    assert len(selects) <= 12, selects


async def test_group_list_batches_summaries(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "grouplist-alice@example.com")
    _bob, bob_me = await _user(client, "grouplist-bob@example.com")
    from app.services import ratelimit

    for index in range(6):
        ratelimit.reset()
        created = await client.post(
            "/api/v1/group-dms",
            headers=alice,
            json={"name": f"批量群 {index}", "member_ids": [bob_me["id"]]},
        )
        assert created.status_code == 201, created.text

    from sqlalchemy import event

    from app.db import engine

    statements: list[str] = []

    def record(_conn, _cursor, statement, _parameters, _context, _many):  # noqa: ANN001
        statements.append(statement)

    event.listen(engine.sync_engine, "before_cursor_execute", record)
    try:
        listed = await client.get("/api/v1/group-dms", headers=alice)
    finally:
        event.remove(engine.sync_engine, "before_cursor_execute", record)

    assert listed.status_code == 200, listed.text
    assert len(listed.json()) == 6
    selects = [
        statement
        for statement in statements
        if statement.lstrip().upper().startswith("SELECT")
    ]
    assert len(selects) <= 10, selects


async def test_group_announcement_owner_only(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "announce-alice@example.com")
    bob, bob_me = await _user(client, "announce-bob@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "公告群", "member_ids": [bob_me["id"]]},
    )
    assert created.status_code == 201, created.text
    group_id = created.json()["id"]

    updated = await client.patch(
        f"/api/v1/group-dms/{group_id}/announcement",
        headers=alice,
        json={"text": "  本周六 20:00 语音活动  "},
    )
    assert updated.status_code == 200, updated.text
    body = updated.json()
    assert body["announcement"] == "本周六 20:00 语音活动"
    assert body["announcement_by"] == alice_me["id"]
    assert body["announcement_updated_at"]

    detail = await client.get(f"/api/v1/group-dms/{group_id}", headers=bob)
    assert detail.status_code == 200
    assert detail.json()["announcement"] == "本周六 20:00 语音活动"
    listed = await client.get("/api/v1/group-dms", headers=bob)
    assert listed.json()[0]["announcement"] == "本周六 20:00 语音活动"

    denied = await client.patch(
        f"/api/v1/group-dms/{group_id}/announcement",
        headers=bob,
        json={"text": "篡改"},
    )
    assert denied.status_code == 404

    too_long = await client.patch(
        f"/api/v1/group-dms/{group_id}/announcement",
        headers=alice,
        json={"text": "长" * 1001},
    )
    assert too_long.status_code == 422

    cleared = await client.patch(
        f"/api/v1/group-dms/{group_id}/announcement",
        headers=alice,
        json={"text": "   "},
    )
    assert cleared.status_code == 200
    assert cleared.json()["announcement"] == ""
    assert cleared.json()["announcement_by"] is None
    assert cleared.json()["announcement_updated_at"] is None


async def test_group_member_roles_permissions(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "role-alice@example.com")
    bob, bob_me = await _user(client, "role-bob@example.com")
    carol, carol_me = await _user(client, "role-carol@example.com")
    dave, dave_me = await _user(client, "role-dave@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "角色群", "member_ids": [bob_me["id"], carol_me["id"], dave_me["id"]]},
    )
    assert created.status_code == 201, created.text
    group_id = created.json()["id"]

    promoted = await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{bob_me['id']}/role",
        headers=alice,
        json={"role": "admin"},
    )
    assert promoted.status_code == 200, promoted.text
    roles = {m["id"]: m["role"] for m in promoted.json()["members"]}
    assert roles[alice_me["id"]] == "owner"
    assert roles[bob_me["id"]] == "admin"
    assert roles[carol_me["id"]] == "member"

    # 管理员可改名、发公告、移除普通成员。
    renamed = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "管理员改名"}
    )
    assert renamed.status_code == 200, renamed.text
    announcement = await client.patch(
        f"/api/v1/group-dms/{group_id}/announcement",
        headers=bob,
        json={"text": "管理员公告"},
    )
    assert announcement.status_code == 200, announcement.text
    removed = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{carol_me['id']}", headers=bob
    )
    assert removed.status_code == 204

    # 管理员不能移除其他管理员，也不能设置角色。
    await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{dave_me['id']}/role",
        headers=alice,
        json={"role": "admin"},
    )
    denied_remove = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{dave_me['id']}", headers=bob
    )
    assert denied_remove.status_code == 404
    denied_promote = await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{dave_me['id']}/role",
        headers=bob,
        json={"role": "member"},
    )
    assert denied_promote.status_code == 404

    # 群主角色不可修改；群主可移除管理员。
    own_role = await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{alice_me['id']}/role",
        headers=alice,
        json={"role": "member"},
    )
    assert own_role.status_code == 400
    removed_admin = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{dave_me['id']}", headers=alice
    )
    assert removed_admin.status_code == 204

    # 取消管理员后恢复普通成员权限。
    demoted = await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{bob_me['id']}/role",
        headers=alice,
        json={"role": "member"},
    )
    assert demoted.status_code == 200
    denied_rename = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "越权"}
    )
    assert denied_rename.status_code == 404


async def test_group_permission_toggles(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "perm-alice@example.com")
    bob, bob_me = await _user(client, "perm-bob@example.com")
    carol, carol_me = await _user(client, "perm-carol@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "权限群", "member_ids": [bob_me["id"], carol_me["id"]]},
    )
    group_id = created.json()["id"]
    await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{bob_me['id']}/role",
        headers=alice,
        json={"role": "admin"},
    )

    toggled = await client.patch(
        f"/api/v1/group-dms/{group_id}/permissions",
        headers=alice,
        json={"admin_can_edit_info": False, "admin_can_manage_members": False},
    )
    assert toggled.status_code == 200, toggled.text
    assert toggled.json()["admin_can_edit_info"] is False
    assert toggled.json()["admin_can_manage_members"] is False

    denied_rename = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "越权"}
    )
    assert denied_rename.status_code == 404
    denied_remove = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{carol_me['id']}", headers=bob
    )
    assert denied_remove.status_code == 404

    no_add = await client.patch(
        f"/api/v1/group-dms/{group_id}/permissions",
        headers=alice,
        json={"members_can_add": False},
    )
    assert no_add.status_code == 200
    dave_tokens = await register(client, "perm-dave@example.com")
    dave = {"Authorization": f"Bearer {dave_tokens['access_token']}"}
    dave_me = await me(client, dave)
    denied_add = await client.post(
        f"/api/v1/group-dms/{group_id}/members",
        headers=carol,
        json={"user_ids": [dave_me["id"]]},
    )
    assert denied_add.status_code == 404


async def test_group_custom_roles(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "role-label-alice@example.com")
    bob, bob_me = await _user(client, "role-label-bob@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "标签群", "member_ids": [bob_me["id"]]},
    )
    group_id = created.json()["id"]
    role = await client.post(
        f"/api/v1/group-dms/{group_id}/roles",
        headers=alice,
        json={"name": "内测", "color": 0x57F287},
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["roles"][0]["id"]

    assigned = await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{bob_me['id']}/custom-role",
        headers=alice,
        json={"role_id": role_id},
    )
    assert assigned.status_code == 200, assigned.text
    bob_data = next(m for m in assigned.json()["members"] if m["id"] == bob_me["id"])
    assert bob_data["custom_role_id"] == role_id

    denied = await client.post(
        f"/api/v1/group-dms/{group_id}/roles",
        headers=bob,
        json={"name": "越权"},
    )
    assert denied.status_code == 404

    deleted = await client.delete(
        f"/api/v1/group-dms/{group_id}/roles/{role_id}", headers=alice
    )
    assert deleted.status_code == 204
    detail = await client.get(f"/api/v1/group-dms/{group_id}", headers=alice)
    assert detail.json()["roles"] == []
    bob_data = next(m for m in detail.json()["members"] if m["id"] == bob_me["id"])
    assert bob_data["custom_role_id"] is None


async def test_group_custom_role_permissions(client: AsyncClient) -> None:
    alice, alice_me = await _user(client, "crp-alice@example.com")
    bob, bob_me = await _user(client, "crp-bob@example.com")
    carol, carol_me = await _user(client, "crp-carol@example.com")
    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "角色权限群", "member_ids": [bob_me["id"], carol_me["id"]]},
    )
    group_id = created.json()["id"]
    role = await client.post(
        f"/api/v1/group-dms/{group_id}/roles",
        headers=alice,
        json={
            "name": "运营",
            "can_manage_members": True,
            "can_edit_info": True,
        },
    )
    role_id = role.json()["roles"][0]["id"]
    await client.patch(
        f"/api/v1/group-dms/{group_id}/members/{bob_me['id']}/custom-role",
        headers=alice,
        json={"role_id": role_id},
    )
    renamed = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "运营改名"}
    )
    assert renamed.status_code == 200, renamed.text
    removed = await client.delete(
        f"/api/v1/group-dms/{group_id}/members/{carol_me['id']}", headers=bob
    )
    assert removed.status_code == 204

    updated = await client.patch(
        f"/api/v1/group-dms/{group_id}/roles/{role_id}",
        headers=alice,
        json={"can_manage_members": False, "can_edit_info": False},
    )
    assert updated.status_code == 200, updated.text
    denied = await client.patch(
        f"/api/v1/group-dms/{group_id}", headers=bob, json={"name": "越权"}
    )
    assert denied.status_code == 404
