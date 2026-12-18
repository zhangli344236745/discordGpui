from datetime import timedelta

from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import MessageReminder
from app.services import reminders
from tests.conftest import auth_headers, create_server, first_channel


async def test_reminder_create_cancel_and_deliver(client: AsyncClient) -> None:
    headers = await auth_headers(client, "reminder-owner@example.com")
    server = await create_server(client, headers, "提醒服")
    channel = await first_channel(client, headers, server["id"])
    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=headers,
        json={"content": "记得回来看这条"},
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    created = await client.post(
        "/api/v1/reminders",
        headers=headers,
        json={"kind": "channel", "message_id": message_id, "minutes": 10},
    )
    assert created.status_code == 201, created.text
    reminder = created.json()
    assert reminder["title"] == f"#{channel['name']}"
    assert "记得回来看这条" in reminder["body"]

    listed = await client.get(
        f"/api/v1/reminders?message_id={message_id}", headers=headers
    )
    assert [row["id"] for row in listed.json()] == [reminder["id"]]

    canceled = await client.delete(f"/api/v1/reminders/{reminder['id']}", headers=headers)
    assert canceled.status_code == 204
    listed = await client.get(
        f"/api/v1/reminders?message_id={message_id}", headers=headers
    )
    assert listed.json() == []

    again = await client.post(
        "/api/v1/reminders",
        headers=headers,
        json={"kind": "channel", "message_id": message_id, "minutes": 10},
    )
    assert again.status_code == 201, again.text

    async with SessionLocal() as db:
        row = await db.scalar(
            select(MessageReminder).where(MessageReminder.id == again.json()["id"])
        )
        assert row is not None
        row.remind_at = utcnow() - timedelta(minutes=1)
        await db.commit()
        delivered = await reminders.deliver_due(db)
        assert delivered == 1
        await db.commit()

    notifications = await client.get("/api/v1/notifications", headers=headers)
    assert notifications.status_code == 200, notifications.text
    reminder_item = next(
        item for item in notifications.json()["items"] if item["kind"] == "reminder"
    )
    assert reminder_item["target_kind"] == "reminder"
    assert reminder_item["target_id"] == f"channel:{channel['id']}:{message_id}"
    listed = await client.get(
        f"/api/v1/reminders?message_id={message_id}", headers=headers
    )
    assert listed.json() == []


async def test_reminder_minutes_bounds(client: AsyncClient) -> None:
    headers = await auth_headers(client, "reminder-bounds@example.com")
    server = await create_server(client, headers, "提醒边界服")
    channel = await first_channel(client, headers, server["id"])
    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=headers,
        json={"content": "边界提醒"},
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    maxed = await client.post(
        "/api/v1/reminders",
        headers=headers,
        json={"kind": "channel", "message_id": message_id, "minutes": 10080},
    )
    assert maxed.status_code == 201, maxed.text
    canceled = await client.delete(
        f"/api/v1/reminders/{maxed.json()['id']}", headers=headers
    )
    assert canceled.status_code == 204

    over = await client.post(
        "/api/v1/reminders",
        headers=headers,
        json={"kind": "channel", "message_id": message_id, "minutes": 10081},
    )
    assert over.status_code == 422
    zero = await client.post(
        "/api/v1/reminders",
        headers=headers,
        json={"kind": "channel", "message_id": message_id, "minutes": 0},
    )
    assert zero.status_code == 422
