from httpx import AsyncClient

from tests.conftest import me, register


async def test_join_welcome_message(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"welcome_channel_id": channel_id},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["welcome_channel_id"] == channel_id

    invite = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    tokens = await register(client, "welcome-msg@example.com")
    carol = {"Authorization": f"Bearer {tokens['access_token']}"}
    carol_user = await me(client, carol)
    accepted = await client.post(
        f"/api/v1/invites/{invite.json()['code']}/accept", headers=carol
    )
    assert accepted.status_code == 200, accepted.text

    messages = (
        await client.get(
            f"/api/v1/channels/{channel_id}/messages?limit=50", headers=alice
        )
    ).json()
    items = messages["items"] if isinstance(messages, dict) else messages
    welcome = [item for item in items if "欢迎" in item["content"]]
    assert welcome
    message = welcome[0]
    assert carol_user["display_name"] in message["content"]
    assert world["server"]["name"] in message["content"]
    assert message["author"]["bot"] is True
    assert message["author"]["name"] == "系统"

    custom = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"welcome_message_template": "{user} 来到 {server}"},
    )
    assert custom.status_code == 200, custom.text
    assert custom.json()["welcome_message_template"] == "{user} 来到 {server}"

    second = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    tokens = await register(client, "welcome-msg-2@example.com")
    dave = {"Authorization": f"Bearer {tokens['access_token']}"}
    dave_user = await me(client, dave)
    await client.post(f"/api/v1/invites/{second.json()['code']}/accept", headers=dave)
    after = (
        await client.get(
            f"/api/v1/channels/{channel_id}/messages?limit=50", headers=alice
        )
    ).json()
    after_items = after["items"] if isinstance(after, dict) else after
    assert any(
        f"{dave_user['display_name']} 来到 {world['server']['name']}"
        == item["content"]
        for item in after_items
    )

    cleared = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"welcome_channel_id": None},
    )
    assert cleared.status_code == 200, cleared.text
    assert cleared.json()["welcome_channel_id"] is None

    before = len(after_items)
    third = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    tokens = await register(client, "welcome-msg-3@example.com")
    erin = {"Authorization": f"Bearer {tokens['access_token']}"}
    await client.post(f"/api/v1/invites/{third.json()['code']}/accept", headers=erin)
    final = (
        await client.get(
            f"/api/v1/channels/{channel_id}/messages?limit=50", headers=alice
        )
    ).json()
    final_items = final["items"] if isinstance(final, dict) else final
    assert len(final_items) == before
