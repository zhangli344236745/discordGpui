from datetime import UTC, datetime, timedelta

from httpx import AsyncClient

from tests.conftest import add_member


async def test_event_checkin_flow(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    created = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "签到测试",
            "channel_id": channel_id,
            "starts_at": (datetime.now(UTC) + timedelta(minutes=10)).isoformat(),
            "duration_minutes": 60,
        },
    )
    assert created.status_code == 201, created.text
    event = created.json()
    assert event["checked_in"] is False
    assert event["checked_in_count"] == 0

    denied = await client.put(
        f"/api/v1/events/{event['id']}/checkin",
        headers=bob,
        json={"checked_in": True},
    )
    assert denied.status_code == 400, denied.text

    rsvp = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 15},
    )
    assert rsvp.status_code == 200, rsvp.text
    assert rsvp.json()["checked_in"] is False

    checked = await client.put(
        f"/api/v1/events/{event['id']}/checkin",
        headers=bob,
        json={"checked_in": True},
    )
    assert checked.status_code == 200, checked.text
    assert checked.json()["checked_in"] is True
    assert checked.json()["checked_in_count"] == 1

    again = await client.put(
        f"/api/v1/events/{event['id']}/checkin",
        headers=bob,
        json={"checked_in": True},
    )
    assert again.json()["checked_in"] is True
    assert again.json()["checked_in_count"] == 1

    attendees = (
        await client.get(f"/api/v1/events/{event['id']}/attendees", headers=bob)
    ).json()
    assert len(attendees) == 1
    assert attendees[0]["checked_in"] is True
    assert attendees[0]["checked_in_at"]

    undone = await client.put(
        f"/api/v1/events/{event['id']}/checkin",
        headers=bob,
        json={"checked_in": False},
    )
    assert undone.json()["checked_in"] is False
    assert undone.json()["checked_in_count"] == 0

    await client.put(
        f"/api/v1/events/{event['id']}/checkin",
        headers=bob,
        json={"checked_in": True},
    )
    cancelled = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": False},
    )
    assert cancelled.status_code == 200, cancelled.text
    assert cancelled.json()["going_count"] == 0
    assert cancelled.json()["checked_in_count"] == 0
