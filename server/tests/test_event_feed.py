from datetime import UTC, datetime, timedelta

from httpx import AsyncClient

from tests.conftest import add_member


async def test_event_feed_token_and_ics(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    created = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "周会, 同步",
            "description": "第一行\n第二行",
            "channel_id": channel_id,
            "starts_at": (datetime.now(UTC) + timedelta(days=1)).isoformat(),
            "duration_minutes": 60,
        },
    )
    assert created.status_code == 201, created.text

    status = await client.get(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=alice
    )
    assert status.status_code == 200, status.text
    assert status.json() == {"enabled": False, "created_at": None}

    denied = await client.post(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=bob
    )
    assert denied.status_code == 403

    token = await client.post(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=alice
    )
    assert token.status_code == 200, token.text
    url = token.json()["url"]
    assert "/api/v1/event-feeds/" in url and url.endswith(".ics")

    status = await client.get(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=alice
    )
    assert status.status_code == 200, status.text
    assert status.json()["enabled"] is True
    assert status.json()["created_at"]

    path = url.split("/api/v1", 1)[1]
    feed = await client.get(f"/api/v1{path}")
    assert feed.status_code == 200, feed.text
    assert feed.headers["content-type"].startswith("text/calendar")
    body = feed.text
    assert "BEGIN:VCALENDAR" in body
    assert "BEGIN:VEVENT" in body
    assert "SUMMARY:周会\\, 同步" in body
    assert "DESCRIPTION:第一行\\n第二行" in body
    assert f"LOCATION:{world['channel']['name']}" in body

    revoked = await client.delete(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=alice
    )
    assert revoked.status_code == 204
    gone = await client.get(f"/api/v1{path}")
    assert gone.status_code == 404
    status = await client.get(
        f"/api/v1/servers/{server_id}/events/feed-token", headers=alice
    )
    assert status.json() == {"enabled": False, "created_at": None}
