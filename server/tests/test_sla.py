from datetime import UTC, datetime, timedelta

from httpx import AsyncClient
from sqlalchemy import delete, select

from app.db import SessionLocal
from app.ids import new_id
from app.models import ServiceCheck
from app.services import health_monitor


async def test_health_sampling_and_sla(client: AsyncClient) -> None:
    assert await health_monitor.sample_once() == 5

    async with SessionLocal() as db:
        await db.execute(delete(ServiceCheck))
        now = datetime.now(UTC)
        for index, status in enumerate(("operational", "degraded", "operational")):
            db.add(
                ServiceCheck(
                    id=new_id(),
                    component="api",
                    status=status,
                    checked_at=now - timedelta(minutes=2 - index),
                )
            )
        await db.commit()

    response = await client.get("/api/v1/status/sla?days=7")
    assert response.status_code == 200, response.text
    data = response.json()
    assert data["days"] == 7
    assert len(data["components"]) == 5
    api = next(item for item in data["components"] if item["key"] == "api")
    assert api["checks"] == 3
    assert api["incidents"] == 1
    assert api["uptime"] == 66.67
    assert len(data["daily"]) == 7
    assert sum(item["checks"] for item in data["daily"]) == 3

    today = next(item for item in data["daily"] if item["date"] == now.date().isoformat())
    assert today["uptime"] == 66.67

    bad = await client.get("/api/v1/status/sla?days=0")
    assert bad.status_code == 200
    assert bad.json()["days"] == 1


async def test_sla_incident_notifications(client: AsyncClient, monkeypatch) -> None:
    from app.config import settings
    from app.models import Notification, ServiceIncident, User
    from app.services import health, mailer
    from tests.conftest import auth_headers

    await auth_headers(client, "sla-admin@example.com")
    original = settings.platform_admin_emails
    settings.platform_admin_emails = "sla-admin@example.com"
    degraded = [
        {"key": "api", "name": "API", "status": "degraded"},
        {"key": "database", "name": "数据库", "status": "operational"},
    ]
    healthy = [dict(item, status="operational") for item in degraded]

    async def fake_components(_db):
        return degraded

    async def fake_healthy(_db):
        return healthy

    webhook_events = []

    async def fake_webhook(payload):
        webhook_events.append(payload)

    async def fake_webhook_recover(payload):
        webhook_events.append(payload)

    try:
        monkeypatch.setattr(health_monitor, "_post_webhook", fake_webhook)
        mailer.outbox.clear()
        monkeypatch.setattr(health, "components", fake_components)
        assert await health_monitor.sample_once() == 2
        async with SessionLocal() as db:
            incidents = (
                await db.scalars(select(ServiceIncident))
            ).all()
            assert len(incidents) == 1
            assert incidents[0].ended_at is None
            admin_row = await db.scalar(
                select(User).where(User.email == "sla-admin@example.com")
            )
            notes = (
                await db.scalars(
                    select(Notification).where(
                        Notification.user_id == admin_row.id,
                        Notification.kind == "sla_alert",
                    )
                )
            ).all()
            assert len(notes) == 1
            assert notes[0].title == "服务降级"
        assert any(mail["subject"] == "服务降级" for mail in mailer.outbox)
        assert webhook_events[-1]["event"] == "sla.degraded"

        # 同一降级状态不重复通知
        await health_monitor.sample_once()
        async with SessionLocal() as db:
            assert len((await db.scalars(select(ServiceIncident))).all()) == 1

        monkeypatch.setattr(health_monitor, "_post_webhook", fake_webhook_recover)
        monkeypatch.setattr(health, "components", fake_healthy)
        await health_monitor.sample_once()
        async with SessionLocal() as db:
            incidents = (await db.scalars(select(ServiceIncident))).all()
            assert incidents[0].ended_at is not None
            recovery = (
                await db.scalars(
                    select(Notification).where(Notification.kind == "sla_alert")
                )
            ).all()
            assert any(item.title == "服务恢复" for item in recovery)
        assert webhook_events[-1]["event"] == "sla.recovered"
        assert webhook_events[-1]["minutes"] >= 0

        sla = await client.get("/api/v1/status/sla?days=7")
        assert sla.status_code == 200
        assert sla.json()["incidents"][0]["detail"] == "API"
        assert sla.json()["incidents"][0]["ended_at"] is not None
    finally:
        settings.platform_admin_emails = original
