from httpx import AsyncClient

from tests.conftest import auth_headers, create_server, first_channel, me


async def test_invite_analytics_counts_joins(client: AsyncClient) -> None:
    owner = await auth_headers(client, "invite-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "增长服")
    channel = await first_channel(client, owner, server["id"])

    created = await client.post(
        f"/api/v1/channels/{channel['id']}/invites",
        headers=owner,
        json={"expiry": "never", "max_uses": 10},
    )
    assert created.status_code == 201, created.text
    code = created.json()["code"]

    member = await auth_headers(client, "invite-member@example.com")
    accepted = await client.post(f"/api/v1/invites/{code}/accept", headers=member)
    assert accepted.status_code == 200, accepted.text

    again = await client.post(f"/api/v1/invites/{code}/accept", headers=member)
    assert again.status_code == 200, again.text

    analytics = await client.get(
        f"/api/v1/servers/{server['id']}/invite-analytics", headers=owner
    )
    assert analytics.status_code == 200, analytics.text
    body = analytics.json()
    assert body["total_joins"] == 1
    assert body["unique_users"] == 1
    assert body["last_7_days"] == 1
    row = next(item for item in body["invites"] if item["code"] == code)
    assert row["joins"] == 1
    assert row["unique_users"] == 1
    assert row["creator_name"] == owner_me["display_name"]
    assert body["leaderboard"][0]["user_id"] == owner_me["id"]
    assert body["leaderboard"][0]["joins"] == 1

    denied = await client.get(
        f"/api/v1/servers/{server['id']}/invite-analytics", headers=member
    )
    assert denied.status_code == 403
