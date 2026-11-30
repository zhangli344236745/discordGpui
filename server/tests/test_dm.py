from httpx import AsyncClient

from tests.conftest import me, register


async def _new_user(client: AsyncClient, email: str) -> tuple[dict, dict]:
    tokens = await register(client, email)
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    return headers, await me(client, headers)


async def test_dm_message_nonce_unread_and_patch(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    dm_id = world["dm_id"]

    first = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"content": "在吗", "client_nonce": "nonce-1"},
    )
    assert first.status_code == 201, first.text
    retry = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"content": "在吗", "client_nonce": "nonce-1"},
    )
    assert retry.status_code == 201 and retry.json()["id"] == first.json()["id"]
    assert first.json()["client_nonce"] == "nonce-1"
    assert retry.json()["client_nonce"] == "nonce-1"

    history = (await client.get(f"/api/v1/dms/{dm_id}/messages", headers=bob)).json()
    assert [m["id"] for m in history["items"]] == [first.json()["id"]]

    bob_list = (await client.get("/api/v1/dms", headers=bob)).json()
    assert bob_list[0]["unread"] == 1
    alice_list = (await client.get("/api/v1/dms", headers=alice)).json()
    assert alice_list[0]["unread"] == 0

    read = await client.patch(f"/api/v1/dms/{dm_id}/read", headers=bob, json={})
    assert read.status_code == 200
    assert (await client.get("/api/v1/dms", headers=bob)).json()[0]["unread"] == 0

    pinned = await client.patch(f"/api/v1/dms/{dm_id}", headers=alice, json={"pinned": True})
    assert pinned.status_code == 200 and pinned.json()["pinned"] is True
    assert (await client.get("/api/v1/dms", headers=bob)).json()[0]["pinned"] is False

    closed = await client.patch(f"/api/v1/dms/{dm_id}", headers=alice, json={"closed": True})
    assert closed.json()["closed"] is True
    reopened = await client.post("/api/v1/dms", headers=bob, json={"user_id": world["alice_user"]["id"]})
    assert reopened.status_code in (200, 201)
    assert reopened.json()["dm"]["closed"] is False


async def test_dm_attachments_send_and_forward(client: AsyncClient, world: dict) -> None:
    import io

    from PIL import Image

    alice = world["alice"]
    dm_id = world["dm_id"]

    def png() -> bytes:
        image = Image.new("RGB", (40, 40), (20, 160, 120))
        buffer = io.BytesIO()
        image.save(buffer, format="PNG")
        return buffer.getvalue()

    async def upload() -> tuple[str, dict]:
        data = png()
        init = await client.post(
            "/api/v1/uploads",
            headers=alice,
            json={"filename": "dm.png", "size": len(data), "mime": "image/png"},
        )
        assert init.status_code == 201, init.text
        put = await client.put(init.json()["upload_url"], headers=alice, content=data)
        assert put.status_code == 204, put.text
        return init.json()["file_id"], init.json()

    file_id, _ = await upload()
    sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"content": "", "attachment_ids": [file_id]},
    )
    assert sent.status_code == 201, sent.text
    body = sent.json()
    assert body["type"] == "attachment"
    assert len(body["attachments"]) == 1
    assert body["attachments"][0]["filename"] == "dm.png"

    listed = await client.get(f"/api/v1/dms/{dm_id}/messages", headers=alice)
    assert listed.status_code == 200
    assert listed.json()["items"][-1]["attachments"][0]["id"] == body["attachments"][0]["id"]

    channel_file, _ = await upload()
    channel_message = await client.post(
        f"/api/v1/channels/{world['channel']['id']}/messages",
        headers=alice,
        json={"content": "带图消息", "attachment_ids": [channel_file]},
    )
    assert channel_message.status_code == 201, channel_message.text
    forwarded = await client.post(
        f"/api/v1/messages/{channel_message.json()['id']}/forward",
        headers=alice,
        json={"target_dm_id": dm_id},
    )
    assert forwarded.status_code == 201, forwarded.text
    copy = forwarded.json()
    assert len(copy["attachments"]) == 1
    assert copy["attachments"][0]["id"] != channel_message.json()["attachments"][0]["id"]
    assert copy["payload"]["forward_attachment_count"] == 1


async def test_dm_sticker_and_gif_messages(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    dm_id = world["dm_id"]

    sticker = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"sticker_id": "laugh"},
    )
    assert sticker.status_code == 201, sticker.text
    assert sticker.json()["type"] == "sticker"
    assert sticker.json()["payload"]["sticker"]["url"].endswith("/catalog/stickers/laugh.png")

    gif = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"gif_id": "party"},
    )
    assert gif.status_code == 201, gif.text
    assert gif.json()["type"] == "gif"
    assert gif.json()["payload"]["gif"]["title"] == "庆祝"

    missing = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"sticker_id": "nope"},
    )
    assert missing.status_code == 404

    mixed = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=alice,
        json={"sticker_id": "laugh", "gif_id": "party"},
    )
    assert mixed.status_code == 400

    listed = await client.get(f"/api/v1/dms/{dm_id}/messages", headers=alice)
    types = [item["type"] for item in listed.json()["items"]]
    assert "sticker" in types and "gif" in types


async def test_dm_isolation_and_validation(client: AsyncClient, world: dict) -> None:
    dm_id = world["dm_id"]
    carol, _carol_user = await _new_user(client, "carol@example.com")

    outsider = await client.get(f"/api/v1/dms/{dm_id}/messages", headers=carol)
    assert outsider.status_code == 404

    empty = await client.post(f"/api/v1/dms/{dm_id}/messages", headers=world["alice"], json={"content": "   "})
    assert empty.status_code == 400

    self_dm = await client.post(
        "/api/v1/dms", headers=world["alice"], json={"user_id": world["alice_user"]["id"]}
    )
    assert self_dm.status_code == 400


async def test_stranger_message_request_flow(client: AsyncClient, world: dict) -> None:
    bob = world["bob"]
    carol, carol_user = await _new_user(client, "carol@example.com")

    opened = await client.post(
        "/api/v1/dms", headers=carol, json={"user_id": world["bob_user"]["id"], "first_message": "你好，我是 Carol"}
    )
    assert opened.status_code == 201, opened.text
    body = opened.json()
    assert body["kind"] == "request"
    request_id = body["request"]["id"]

    inbox = (await client.get("/api/v1/message-requests", headers=bob)).json()
    assert inbox["count"] == 1
    assert inbox["items"][0]["from_user"]["id"] == carol_user["id"]

    accepted = await client.post(f"/api/v1/message-requests/{request_id}/accept", headers=bob)
    assert accepted.status_code == 200, accepted.text
    dm_id = accepted.json()["dm"]["id"]
    assert accepted.json()["dm"]["last_message"]["content"] == "你好，我是 Carol"

    history = (await client.get(f"/api/v1/dms/{dm_id}/messages", headers=carol)).json()
    assert [m["content"] for m in history["items"]] == ["你好，我是 Carol"]

    again = await client.post(f"/api/v1/message-requests/{request_id}/accept", headers=bob)
    assert again.status_code == 409

    # 已有 DM 后不再是陌生人，直接复用
    direct = await client.post("/api/v1/dms", headers=carol, json={"user_id": world["bob_user"]["id"]})
    assert direct.json()["kind"] == "dm" and direct.json()["dm"]["id"] == dm_id


async def test_message_request_ignore_and_delete(client: AsyncClient, world: dict) -> None:
    bob = world["bob"]
    dave, dave_user = await _new_user(client, "dave@example.com")
    erin, _erin_user = await _new_user(client, "erin@example.com")

    first = await client.post(
        "/api/v1/dms", headers=dave, json={"user_id": world["bob_user"]["id"], "first_message": "hi"}
    )
    request_id = first.json()["request"]["id"]
    ignored = await client.post(f"/api/v1/message-requests/{request_id}/ignore", headers=bob)
    assert ignored.status_code == 200 and ignored.json()["state"] == "ignored"

    ignored_list = (await client.get("/api/v1/message-requests?state=ignored", headers=bob)).json()
    assert [r["id"] for r in ignored_list["items"]] == [request_id]
    assert ignored_list["count"] == 0

    late_accept = await client.post(f"/api/v1/message-requests/{request_id}/accept", headers=bob)
    assert late_accept.status_code == 409

    second = await client.post(
        "/api/v1/dms", headers=erin, json={"user_id": world["bob_user"]["id"], "first_message": "hello"}
    )
    second_id = second.json()["request"]["id"]
    deleted = await client.delete(f"/api/v1/message-requests/{second_id}", headers=bob)
    assert deleted.status_code == 200
    assert (await client.get("/api/v1/message-requests", headers=bob)).json()["items"] == []

    reverse = await client.post(
        "/api/v1/dms", headers=dave, json={"user_id": world["bob_user"]["id"], "first_message": "again"}
    )
    assert reverse.status_code == 201
    # 反向 pending 会被拒绝
    bob_to_dave = await client.post(
        "/api/v1/dms", headers=bob, json={"user_id": dave_user["id"], "first_message": "back"}
    )
    assert bob_to_dave.status_code == 409



async def test_dm_read_states_include_member_names(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    dm_id = world["dm_id"]
    sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages", headers=alice, json={"content": "看看已读"}
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    read = await client.patch(
        f"/api/v1/dms/{dm_id}/read",
        headers=bob,
        json={"last_read_message_id": message_id},
    )
    assert read.status_code == 200, read.text

    states = await client.get(f"/api/v1/dms/{dm_id}/read-states", headers=alice)
    assert states.status_code == 200, states.text
    bob_state = next(item for item in states.json() if item["user_id"] == world["bob_user"]["id"])
    assert bob_state["name"] == world["bob_user"]["display_name"]
    assert bob_state["last_read_message_id"] == message_id
    assert bob_state["updated_at"]


async def test_dm_read_receipt_broadcasts_event(client: AsyncClient, world: dict) -> None:
    from sqlalchemy import select

    from app.db import SessionLocal
    from app.models import GatewayEvent

    sent = await client.post(
        f"/api/v1/dms/{world['dm_id']}/messages",
        headers=world["alice"],
        json={"content": "私信回执"},
    )
    assert sent.status_code == 201, sent.text
    read = await client.patch(
        f"/api/v1/dms/{world['dm_id']}/read",
        headers=world["bob"],
        json={"last_read_message_id": sent.json()["id"]},
    )
    assert read.status_code == 200

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(GatewayEvent.event == "DM_READ_RECEIPT")
            )
        ).all()
    assert any(
        row.payload.get("dm_id") == world["dm_id"]
        and row.payload.get("user_id") == world["bob_user"]["id"]
        and row.payload.get("last_read_message_id") == sent.json()["id"]
        for row in rows
    )


async def test_dm_read_broadcasts_event(client: AsyncClient, world: dict) -> None:
    from sqlalchemy import select

    from app.db import SessionLocal
    from app.models import GatewayEvent

    dm_id = world["dm_id"]
    bob = world["bob"]
    sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=bob,
        json={"content": "私信已读", "client_nonce": "dm-read-1"},
    )
    assert sent.status_code == 201

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(
                    GatewayEvent.scope_kind == "user",
                    GatewayEvent.event == "DM_READ",
                )
            )
        ).all()
    assert any(row.payload.get("dm_id") == dm_id for row in rows)


async def test_dm_history_pagination(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    dm_id = world["dm_id"]

    sent = []
    for index in range(5):
        resp = await client.post(
            f"/api/v1/dms/{dm_id}/messages",
            headers=alice,
            json={"content": f"历史消息 {index}"},
        )
        assert resp.status_code == 201, resp.text
        sent.append(resp.json()["id"])

    seen: list[str] = []
    before: str | None = None
    for _ in range(5):
        path = f"/api/v1/dms/{dm_id}/messages?limit=2"
        if before:
            path += f"&before={before}"
        page = (await client.get(path, headers=alice)).json()
        seen = [item["id"] for item in page["items"]] + seen
        if not page["has_more"]:
            break
        before = page["items"][0]["id"]

    assert seen == sent


async def test_dm_typing_endpoint(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    dm_id = world["dm_id"]

    ok = await client.post(f"/api/v1/dms/{dm_id}/typing", headers=alice)
    assert ok.status_code == 202
    assert ok.json()["ok"] is True

    stranger_headers, _ = await _new_user(client, "stranger-typing@example.com")
    denied = await client.post(f"/api/v1/dms/{dm_id}/typing", headers=stranger_headers)
    assert denied.status_code == 404


async def test_dm_list_batches_summaries(client: AsyncClient) -> None:
    alice, alice_me = await _new_user(client, "dmlist-alice@example.com")
    partner_ids = []
    for index in range(6):
        _headers, partner = await _new_user(client, f"dmlist-{index}@example.com")
        partner_ids.append(partner["id"])

    from app.db import SessionLocal
    from app.services.dm import create_or_get_dm

    async with SessionLocal() as db:
        for partner_id in partner_ids:
            await create_or_get_dm(db, alice_me["id"], partner_id)
        await db.commit()

    from sqlalchemy import event

    from app.db import engine

    statements: list[str] = []

    def record(_conn, _cursor, statement, _parameters, _context, _many):  # noqa: ANN001
        statements.append(statement)

    event.listen(engine.sync_engine, "before_cursor_execute", record)
    try:
        listed = await client.get("/api/v1/dms", headers=alice)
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
