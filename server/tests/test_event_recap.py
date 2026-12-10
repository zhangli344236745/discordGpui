from datetime import UTC, datetime, timedelta

from httpx import AsyncClient

from app.db import SessionLocal
from app.services import event_reminders
from tests.conftest import add_member


async def test_event_end_recap_notification(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    upcoming = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "未结束活动",
            "channel_id": channel_id,
            "starts_at": (datetime.now(UTC) + timedelta(hours=1)).isoformat(),
            "duration_minutes": 60,
        },
    )
    assert upcoming.status_code == 201, upcoming.text
    await client.put(
        f"/api/v1/events/{upcoming.json()['id']}/rsvp",
        headers=bob,
        json={"going": True},
    )

    ended_event = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "已结束活动",
            "channel_id": channel_id,
            "starts_at": (datetime.now(UTC) - timedelta(hours=2)).isoformat(),
            "duration_minutes": 60,
        },
    )
    assert ended_event.status_code == 201, ended_event.text
    event_id = ended_event.json()["id"]
    await client.put(
        f"/api/v1/events/{event_id}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 15},
    )
    await client.put(
        f"/api/v1/events/{event_id}/checkin",
        headers=bob,
        json={"checked_in": True},
    )

    async with SessionLocal() as db:
        assert await event_reminders.deliver_ended(db) == 1
        assert await event_reminders.deliver_ended(db) == 0

    notifications = await client.get("/api/v1/notifications", headers=bob)
    assert notifications.status_code == 200, notifications.text
    recap = [
        item
        for item in notifications.json()["items"]
        if "活动回顾" in item["title"]
    ]
    assert len(recap) == 1
    assert "已结束活动" in recap[0]["title"]
    assert "报名 1 人" in recap[0]["body"]
    assert "签到 1 人" in recap[0]["body"]
