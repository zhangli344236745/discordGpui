from httpx import AsyncClient

from tests.conftest import me, register


async def test_join_roles_are_assigned_on_join(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    role = await client.post(
        f"/api/v1/servers/{server_id}/roles",
        headers=alice,
        json={"name": "新人", "color": 0x57F287},
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["id"]

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_role_ids": [role_id]},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["join_role_ids"] == [role_id]

    invalid = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_role_ids": ["missing-role"]},
    )
    assert invalid.status_code == 404

    invite = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    tokens = await register(client, "join-role@example.com")
    carol = {"Authorization": f"Bearer {tokens['access_token']}"}
    carol_user = await me(client, carol)
    accepted = await client.post(
        f"/api/v1/invites/{invite.json()['code']}/accept", headers=carol
    )
    assert accepted.status_code == 200, accepted.text

    members = (
        await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)
    ).json()
    row = next(item for item in members if item["user_id"] == carol_user["id"])
    assert role_id in row["role_ids"]
