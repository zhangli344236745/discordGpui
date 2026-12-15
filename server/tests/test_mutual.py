from httpx import AsyncClient

from tests.conftest import add_member, register


async def test_mutual_servers_friends_and_dms(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    alice_id = world["alice_user"]["id"]
    await add_member(server_id, bob_id)

    sent = await client.post(
        "/api/v1/friends/requests",
        headers=alice,
        json={"username": "bob_u", "tag": world["bob_user"]["tag"]},
    )
    assert sent.status_code == 201, sent.text
    accepted = await client.post(
        f"/api/v1/friends/requests/{sent.json()['id']}/accept", headers=bob
    )
    assert accepted.status_code == 200, accepted.text

    # 共同好友是「双方都加了的第三人」，不包含彼此。
    carol_tokens = await register(client, "carol@example.com")
    carol = {"Authorization": f"Bearer {carol_tokens['access_token']}"}
    carol_me = await client.get("/api/v1/users/@me", headers=carol)
    carol_id = carol_me.json()["id"]
    for headers in (alice, bob):
        sent = await client.post(
            "/api/v1/friends/requests",
            headers=headers,
            json={"username": "carol_u", "tag": carol_me.json()["tag"]},
        )
        assert sent.status_code == 201, sent.text
        accepted = await client.post(
            f"/api/v1/friends/requests/{sent.json()['id']}/accept", headers=carol
        )
        assert accepted.status_code == 200, accepted.text

    mutual = await client.get(f"/api/v1/users/{bob_id}/mutual", headers=alice)
    assert mutual.status_code == 200, mutual.text
    body = mutual.json()
    assert body["servers"] == [server_id]
    assert body["friends"] == [carol_id]
    assert body["dms"] == [world["dm_id"]]

    reverse = await client.get(f"/api/v1/users/{alice_id}/mutual", headers=bob)
    assert reverse.json()["servers"] == [server_id]
    assert reverse.json()["friends"] == [carol_id]

    missing = await client.get("/api/v1/users/missing/mutual", headers=alice)
    assert missing.status_code == 200
    assert missing.json() == {"servers": [], "friends": [], "dms": []}
