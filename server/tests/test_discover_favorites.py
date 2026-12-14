from httpx import AsyncClient


async def test_discover_favorites_sync(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]

    listed = await client.get("/api/v1/users/@me/discover-favorites", headers=alice)
    assert listed.status_code == 200, listed.text
    assert listed.json() == []

    added = await client.put(
        f"/api/v1/users/@me/discover-favorites/{server_id}", headers=alice
    )
    assert added.status_code == 204

    listed = await client.get("/api/v1/users/@me/discover-favorites", headers=alice)
    assert listed.json() == [server_id]

    missing = await client.put(
        "/api/v1/users/@me/discover-favorites/missing", headers=alice
    )
    assert missing.status_code == 404

    removed = await client.delete(
        f"/api/v1/users/@me/discover-favorites/{server_id}", headers=alice
    )
    assert removed.status_code == 204
    listed = await client.get("/api/v1/users/@me/discover-favorites", headers=alice)
    assert listed.json() == []
