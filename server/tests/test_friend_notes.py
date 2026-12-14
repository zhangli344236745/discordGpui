from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal
from app.models import GatewayEvent


async def make_friends(client: AsyncClient, world: dict) -> None:
    bob_user = world["bob_user"]
    sent = await client.post(
        "/api/v1/friends/requests",
        headers=world["alice"],
        json={"username": bob_user["username"], "tag": bob_user["tag"]},
    )
    assert sent.status_code == 201, sent.text
    accepted = await client.post(
        f"/api/v1/friends/requests/{sent.json()['id']}/accept", headers=world["bob"]
    )
    assert accepted.status_code == 200, accepted.text


async def test_friend_note_lifecycle(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob_id = world["bob_user"]["id"]
    await make_friends(client, world)

    empty = await client.get("/api/v1/friend-notes", headers=alice)
    assert empty.status_code == 200, empty.text
    assert empty.json() == []

    saved = await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "  周末一起开黑  "}
    )
    assert saved.status_code == 200, saved.text
    assert saved.json() == {"friend_id": bob_id, "note": "周末一起开黑"}

    listed = await client.get("/api/v1/friend-notes", headers=alice)
    assert listed.json() == [{"friend_id": bob_id, "note": "周末一起开黑"}]

    updated = await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "改为语音"}
    )
    assert updated.json()["note"] == "改为语音"

    too_long = await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "x" * 257}
    )
    assert too_long.status_code == 422

    cleared = await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "   "}
    )
    assert cleared.json() == {"friend_id": bob_id, "note": ""}
    assert (await client.get("/api/v1/friend-notes", headers=alice)).json() == []


async def test_friend_note_requires_friendship_and_is_private(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    bob = world["bob"]
    bob_id = world["bob_user"]["id"]

    rejected = await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "不是好友"}
    )
    assert rejected.status_code == 404

    await make_friends(client, world)
    await client.put(
        f"/api/v1/friend-notes/{bob_id}", headers=alice, json={"note": "私密备注"}
    )
    # 备注只对自己可见：对方看不到、也不能改 alice 的记录。
    assert (await client.get("/api/v1/friend-notes", headers=bob)).json() == []
    foreign = await client.put(
        f"/api/v1/friend-notes/{world['alice_user']['id']}",
        headers=bob,
        json={"note": "越权"},
    )
    assert foreign.status_code == 200  # bob 可以记录自己对 alice 的备注
    alice_notes = (await client.get("/api/v1/friend-notes", headers=alice)).json()
    assert alice_notes == [{"friend_id": bob_id, "note": "私密备注"}]

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(
                    GatewayEvent.scope_kind == "user",
                    GatewayEvent.event == "FRIEND_NOTE_UPDATE",
                )
            )
        ).all()
    assert len(rows) >= 1
