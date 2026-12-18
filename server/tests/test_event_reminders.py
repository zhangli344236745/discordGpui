from datetime import UTC, datetime, timedelta

from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal
from app.models import EventRsvp
from app.services import event_reminders
from tests.conftest import add_member


async def test_event_rsvp_reminder_delivery(
    client: AsyncClient, world: dict
) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    starts = datetime.now(UTC) + timedelta(minutes=10)
    created = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "提醒测试",
            "channel_id": channel_id,
            "starts_at": starts.isoformat(),
            "duration_minutes": 60,
        },
    )
    assert created.status_code == 201, created.text
    event = created.json()
    assert event["reminder_minutes"] == 0

    rsvp = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 15},
    )
    assert rsvp.status_code == 200, rsvp.text
    assert rsvp.json()["going"] is True
    assert rsvp.json()["reminder_minutes"] == 15

    async with SessionLocal() as db:
        assert await event_reminders.deliver_due(db) == 1
        assert await event_reminders.deliver_due(db) == 0
        row = await db.scalar(
            select(EventRsvp).where(
                EventRsvp.event_id == event["id"],
                EventRsvp.user_id == world["bob_user"]["id"],
            )
        )
        assert row is not None and row.reminded_at is not None

    notifications = await client.get("/api/v1/notifications", headers=bob)
    assert notifications.status_code == 200, notifications.text
    reminder = next(
        item
        for item in notifications.json()["items"]
        if item["kind"] == "event" and "提醒测试" in item["title"]
    )
    assert reminder["target_kind"] == "channel"
    assert reminder["target_id"] == channel_id

    changed = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 30},
    )
    assert changed.status_code == 200, changed.text
    assert changed.json()["reminder_minutes"] == 30
    async with SessionLocal() as db:
        assert await event_reminders.deliver_due(db) == 1

    off = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 0},
    )
    assert off.status_code == 200, off.text
    assert off.json()["reminder_minutes"] == 0
    async with SessionLocal() as db:
        assert await event_reminders.deliver_due(db) == 0

    cancelled = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": False},
    )
    assert cancelled.status_code == 200, cancelled.text
    assert cancelled.json()["reminder_minutes"] == 0


async def test_event_start_notification(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    starts = datetime.now(UTC) + timedelta(minutes=10)
    created = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "开始通知测试",
            "channel_id": channel_id,
            "starts_at": starts.isoformat(),
            "duration_minutes": 60,
        },
    )
    assert created.status_code == 201, created.text
    event = created.json()
    rsvp = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 0},
    )
    assert rsvp.status_code == 200, rsvp.text

    async with SessionLocal() as db:
        assert await event_reminders.deliver_started(db) == 0

    later = datetime.now(UTC) + timedelta(minutes=15)
    async with SessionLocal() as db:
        assert await event_reminders.deliver_started(db, later) == 1
        assert await event_reminders.deliver_started(db, later) == 0

    notifications = await client.get("/api/v1/notifications", headers=bob)
    assert notifications.status_code == 200, notifications.text
    started = next(
        item
        for item in notifications.json()["items"]
        if item["kind"] == "event" and "活动已开始" in item["title"]
    )
    assert started["target_kind"] == "channel"
    assert started["target_id"] == channel_id


async def test_event_reminder_two_hours_window(
    client: AsyncClient, world: dict
) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    now = datetime.now(UTC)
    starts = now + timedelta(hours=3)
    created = await client.post(
        f"/api/v1/servers/{server_id}/events",
        headers=alice,
        json={
            "title": "两小时提醒测试",
            "channel_id": channel_id,
            "starts_at": starts.isoformat(),
            "duration_minutes": 60,
        },
    )
    assert created.status_code == 201, created.text
    event = created.json()
    rsvp = await client.put(
        f"/api/v1/events/{event['id']}/rsvp",
        headers=bob,
        json={"going": True, "reminder_minutes": 120},
    )
    assert rsvp.status_code == 200, rsvp.text
    assert rsvp.json()["reminder_minutes"] == 120

    outside = starts - timedelta(minutes=121)
    async with SessionLocal() as db:
        assert await event_reminders.deliver_due(db, outside) == 0
    inside = starts - timedelta(minutes=119)
    async with SessionLocal() as db:
        assert await event_reminders.deliver_due(db, inside) == 1
        assert await event_reminders.deliver_due(db, inside) == 0

    notifications = await client.get("/api/v1/notifications", headers=bob)
    assert notifications.status_code == 200, notifications.text
    assert any(
        item["kind"] == "event" and "两小时提醒测试" in item["title"]
        for item in notifications.json()["items"]
    )
