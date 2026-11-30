from httpx import AsyncClient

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
