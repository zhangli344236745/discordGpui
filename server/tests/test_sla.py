from datetime import UTC, datetime, timedelta

from httpx import AsyncClient
from sqlalchemy import delete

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
