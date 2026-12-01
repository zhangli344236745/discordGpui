from httpx import AsyncClient

from app.config import settings
from app.services import error_reporting


async def test_error_aggregation_and_ops_access(
    client: AsyncClient, monkeypatch
) -> None:  # noqa: ANN001
    monkeypatch.setattr(settings, "ops_token", "test-ops-token")
    for _ in range(2):
        await error_reporting.record(
            kind="unhandled",
            message="RuntimeError: boom",
            path="/api/v1/boom",
            method="GET",
            status=500,
            request_id="req-1",
            trace_id="trace-1",
        )

    denied = await client.get("/api/v1/ops/errors")
    assert denied.status_code == 404

    listed = await client.get(
        "/api/v1/ops/errors", headers={"X-Ops-Token": "test-ops-token"}
    )
    assert listed.status_code == 200, listed.text
    items = listed.json()["items"]
    assert len(items) == 1
    assert items[0]["count"] == 2
    assert items[0]["path"] == "/api/v1/boom"
    assert items[0]["request_id"] == "req-1"
