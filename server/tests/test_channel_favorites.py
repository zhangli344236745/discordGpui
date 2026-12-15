from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal
from app.models import GatewayEvent


async def test_channel_favorites_lifecycle(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    channel_id = world["channel"]["id"]
    dm_id = world["dm_id"]

    listed = await client.get("/api/v1/users/@me/channel-favorites", headers=alice)
    assert listed.status_code == 200, listed.text
    assert listed.json() == []

    added = await client.put(
        f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=alice
    )
    assert added.status_code == 204
    again = await client.put(
        f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=alice
    )
    assert again.status_code == 204

    listed = await client.get("/api/v1/users/@me/channel-favorites", headers=alice)
    assert listed.json() == [channel_id]

    dm = await client.put(
        f"/api/v1/users/@me/channel-favorites/{dm_id}", headers=alice
    )
    assert dm.status_code == 404

    missing = await client.put(
        "/api/v1/users/@me/channel-favorites/missing", headers=alice
    )
    assert missing.status_code == 404

    foreign = await client.put(
        f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=bob
    )
    assert foreign.status_code == 404

    removed = await client.delete(
        f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=alice
    )
    assert removed.status_code == 204
    removed_again = await client.delete(
        f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=alice
    )
    assert removed_again.status_code == 204
    listed = await client.get("/api/v1/users/@me/channel-favorites", headers=alice)
    assert listed.json() == []

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(
                    GatewayEvent.scope_kind == "user",
                    GatewayEvent.event == "CHANNEL_FAVORITES_UPDATE",
                )
            )
        ).all()
    assert len(rows) == 2


async def test_channel_favorite_order(client: AsyncClient, world: dict) -> None:
    from tests.conftest import create_channel

    alice = world["alice"]
    server_id = world["server"]["id"]
    first = world["channel"]["id"]
    second = (await create_channel(client, alice, server_id, "收藏二"))["id"]
    third = (await create_channel(client, alice, server_id, "收藏三"))["id"]

    for channel_id in (first, second, third):
        added = await client.put(
            f"/api/v1/users/@me/channel-favorites/{channel_id}", headers=alice
        )
        assert added.status_code == 204

    listed = await client.get("/api/v1/users/@me/channel-favorites", headers=alice)
    assert listed.json() == [first, second, third]

    order = [third, first, second]
    reordered = await client.put(
        "/api/v1/users/@me/channel-favorites/order",
        headers=alice,
        json={"order": order},
    )
    assert reordered.status_code == 204
    listed = await client.get("/api/v1/users/@me/channel-favorites", headers=alice)
    assert listed.json() == order

    duplicate = await client.put(
        "/api/v1/users/@me/channel-favorites/order",
        headers=alice,
        json={"order": [first, first]},
    )
    assert duplicate.status_code == 400

    unknown = await client.put(
        "/api/v1/users/@me/channel-favorites/order",
        headers=alice,
        json={"order": [first, "missing"]},
    )
    assert unknown.status_code == 400

    partial = await client.put(
        "/api/v1/users/@me/channel-favorites/order",
        headers=alice,
        json={"order": [second]},
    )
    assert partial.status_code == 204
