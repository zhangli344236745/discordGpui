from httpx import AsyncClient

from tests.conftest import register


async def test_join_notify_owner_can_be_disabled(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    server_id = world["server"]["id"]

    created = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    assert created.status_code == 201, created.text
    code = created.json()["code"]

    tokens = await register(client, "join-notify@example.com")
    joiner = {"Authorization": f"Bearer {tokens['access_token']}"}
    joined = await client.post(f"/api/v1/invites/{code}/accept", headers=joiner)
    assert joined.status_code == 200, joined.text

    notifications = await client.get("/api/v1/notifications", headers=alice)
    assert notifications.status_code == 200, notifications.text
    items = notifications.json()["items"]
    assert any(
        item["kind"] == "system" and "新成员加入" in item["title"]
        for item in items
    )

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_notify": False},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["join_notify"] is False

    before = len(items)
    second = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    second_code = second.json()["code"]
    second_tokens = await register(client, "join-notify-2@example.com")
    second_joiner = {"Authorization": f"Bearer {second_tokens['access_token']}"}
    assert (
        await client.post(f"/api/v1/invites/{second_code}/accept", headers=second_joiner)
    ).status_code == 200

    notifications = await client.get("/api/v1/notifications", headers=alice)
    assert len(notifications.json()["items"]) == before
