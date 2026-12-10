from httpx import AsyncClient

from tests.conftest import add_member, me, register


async def test_member_analytics_join_leave_and_sources(
    client: AsyncClient, world: dict
) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    invite = await client.post(
        f"/api/v1/channels/{channel_id}/invites",
        headers=alice,
        json={"expiry": "never"},
    )
    tokens = await register(client, "member-analytics@example.com")
    carol = {"Authorization": f"Bearer {tokens['access_token']}"}
    carol_user = await me(client, carol)
    await client.post(f"/api/v1/invites/{invite.json()['code']}/accept", headers=carol)

    analytics = await client.get(
        f"/api/v1/servers/{server_id}/member-analytics?days=30", headers=alice
    )
    assert analytics.status_code == 200, analytics.text
    data = analytics.json()
    assert data["days"] == 30
    assert data["totals"]["joins"] >= 2
    assert data["totals"]["leaves"] == 0
    sources = {row["source"]: row["count"] for row in data["sources"]}
    assert sources.get("create", 0) >= 1
    assert sources.get("invite", 0) >= 1
    assert data["daily"]

    members = (
        await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)
    ).json()
    carol_row = next(item for item in members if item["user_id"] == carol_user["id"])
    assert carol_row["joined_rank"] == max(item["joined_rank"] for item in members)
    assert carol_row["joined_minutes"] <= 1

    filtered = await client.get(
        f"/api/v1/servers/{server_id}/member-analytics?days=30&source=invite",
        headers=alice,
    )
    assert filtered.status_code == 200, filtered.text
    filtered_data = filtered.json()
    assert filtered_data["totals"]["joins"] == 1
    assert filtered_data["totals"]["leaves"] == 0
    assert filtered_data["sources"] == [{"source": "invite", "count": 1}]

    left = await client.post(f"/api/v1/servers/{server_id}/leave", headers=carol)
    assert left.status_code == 204, left.text
    analytics = await client.get(
        f"/api/v1/servers/{server_id}/member-analytics?days=30", headers=alice
    )
    data = analytics.json()
    assert data["totals"]["leaves"] == 1
    assert data["totals"]["net"] == data["totals"]["joins"] - 1

    await add_member(server_id, world["bob_user"]["id"])
    denied = await client.get(
        f"/api/v1/servers/{server_id}/member-analytics?days=30", headers=bob
    )
    assert denied.status_code == 403
