from httpx import AsyncClient

from app.config import settings
from app.services import media_scan
from tests.conftest import auth_headers


async def _upload(client: AsyncClient, headers: dict) -> str:
    created = await client.post(
        "/api/v1/uploads",
        headers=headers,
        json={"filename": "scan.txt", "mime": "text/plain", "size": 5},
    )
    assert created.status_code == 201, created.text
    return created.json()["file_id"]


async def test_media_scan_rejects_malicious(client: AsyncClient) -> None:
    headers = await auth_headers(client, "scan-owner@example.com")
    file_id = await _upload(client, headers)

    async def fake_scan(data: bytes, filename: str, mime: str) -> None:
        raise media_scan.MaliciousMedia("eicar")

    original = media_scan.scan
    media_scan.scan = fake_scan
    try:
        response = await client.put(
            f"/api/v1/uploads/{file_id}/content", headers=headers, content=b"hello"
        )
        assert response.status_code == 400
        assert "安全扫描" in response.json()["error"]["message"]
    finally:
        media_scan.scan = original


async def test_media_scan_unavailable_fail_open_and_closed(client: AsyncClient) -> None:
    headers = await auth_headers(client, "scan-owner2@example.com")

    async def unavailable(data: bytes, filename: str, mime: str) -> None:
        raise media_scan.ScanUnavailable("down")

    original_scan = media_scan.scan
    original_closed = settings.media_scan_fail_closed
    media_scan.scan = unavailable
    try:
        settings.media_scan_fail_closed = False
        file_id = await _upload(client, headers)
        ok = await client.put(
            f"/api/v1/uploads/{file_id}/content", headers=headers, content=b"hello"
        )
        assert ok.status_code == 204

        settings.media_scan_fail_closed = True
        file_id = await _upload(client, headers)
        denied = await client.put(
            f"/api/v1/uploads/{file_id}/content", headers=headers, content=b"hello"
        )
        assert denied.status_code == 503
    finally:
        media_scan.scan = original_scan
        settings.media_scan_fail_closed = original_closed
