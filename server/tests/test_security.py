from httpx import AsyncClient

from app.config import settings
from app.services import ratelimit


async def test_security_headers_present(client: AsyncClient) -> None:
    resp = await client.get("/api/v1/health")
    assert resp.status_code == 200
    assert resp.headers["x-content-type-options"] == "nosniff"
    assert resp.headers["x-frame-options"] == "DENY"
    assert resp.headers["referrer-policy"] == "no-referrer"
    assert "camera=(self)" in resp.headers["permissions-policy"]
    assert "frame-ancestors 'none'" in resp.headers["content-security-policy"]
    assert resp.headers["cache-control"] == "no-store"


async def test_register_rate_limit(client: AsyncClient, monkeypatch) -> None:  # noqa: ANN001
    monkeypatch.setattr(settings, "rate_limit_registrations", 2)
    ratelimit.reset()
    payload = {"password": "password123", "username": "ratelimit"}
    first = await client.post(
        "/api/v1/auth/register",
        json={**payload, "email": "limit-1@example.com"},
    )
    second = await client.post(
        "/api/v1/auth/register",
        json={**payload, "email": "limit-2@example.com"},
    )
    third = await client.post(
        "/api/v1/auth/register",
        json={**payload, "email": "limit-3@example.com"},
    )
    assert first.status_code == 201, first.text
    assert second.status_code == 201, second.text
    assert third.status_code == 429
    assert third.headers["retry-after"]
