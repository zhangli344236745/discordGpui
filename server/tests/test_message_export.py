from httpx import AsyncClient

from tests.conftest import auth_headers, me, register


async def _message(client: AsyncClient, headers: dict, channel_id: str, content: str) -> dict:
    resp = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=headers, json={"content": content}
    )
    assert resp.status_code == 201, resp.text
    return resp.json()


async def test_channel_export_content_and_permissions(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    first = await _message(client, alice, channel_id, "第一条")
    second = await _message(client, alice, channel_id, "第二条")

    exported = await client.get(
        f"/api/v1/channels/{channel_id}/messages/export", headers=alice
    )
    assert exported.status_code == 200, exported.text
    data = exported.json()
    assert data["export_version"] == 1
    assert data["kind"] == "channel"
    assert data["target"]["id"] == channel_id
    assert data["message_count"] == 2
    assert [item["id"] for item in data["messages"]] == [first["id"], second["id"]]
    assert [item["content"] for item in data["messages"]] == ["第一条", "第二条"]

    outsider = await auth_headers(client, "export-outsider@example.com")
    denied = await client.get(
        f"/api/v1/channels/{channel_id}/messages/export", headers=outsider
    )
    assert denied.status_code == 404


async def test_dm_export_members_only(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    dm_id = world["dm_id"]
    sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages", headers=alice, json={"content": "私信内容"}
    )
    assert sent.status_code == 201, sent.text
    reply = await client.post(
        f"/api/v1/dms/{dm_id}/messages", headers=bob, json={"content": "回复"}
    )
    assert reply.status_code == 201, reply.text

    exported = await client.get(f"/api/v1/dms/{dm_id}/messages/export", headers=bob)
    assert exported.status_code == 200, exported.text
    data = exported.json()
    assert data["kind"] == "dm"
    assert data["message_count"] == 2
    assert [item["content"] for item in data["messages"]] == ["私信内容", "回复"]
    assert data["target"]["id"] == dm_id

    outsider = await auth_headers(client, "dm-export-outsider@example.com")
    denied = await client.get(f"/api/v1/dms/{dm_id}/messages/export", headers=outsider)
    assert denied.status_code == 404


async def test_group_export_members_only(client: AsyncClient) -> None:
    alice = await auth_headers(client, "export-group-alice@example.com")
    alice_me = await me(client, alice)
    bob_tokens = await register(client, "export-group-bob@example.com")
    bob = {"Authorization": f"Bearer {bob_tokens['access_token']}"}
    bob_me = await me(client, bob)

    created = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "导出群", "member_ids": [bob_me["id"]]},
    )
    assert created.status_code == 201, created.text
    group_id = created.json()["id"]
    for headers, content in ((alice, "群消息一"), (bob, "群消息二")):
        sent = await client.post(
            f"/api/v1/group-dms/{group_id}/messages",
            headers=headers,
            json={"content": content},
        )
        assert sent.status_code == 201, sent.text

    exported = await client.get(
        f"/api/v1/group-dms/{group_id}/messages/export", headers=alice
    )
    assert exported.status_code == 200, exported.text
    data = exported.json()
    assert data["kind"] == "group"
    assert data["target"]["name"] == "导出群"
    assert data["message_count"] == 2
    assert [item["content"] for item in data["messages"]] == ["群消息一", "群消息二"]
    assert data["messages"][0]["author"]["id"] == alice_me["id"]

    outsider = await auth_headers(client, "group-export-outsider@example.com")
    denied = await client.get(
        f"/api/v1/group-dms/{group_id}/messages/export", headers=outsider
    )
    assert denied.status_code == 404
