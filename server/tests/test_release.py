import json

from httpx import AsyncClient

from app.config import settings


async def test_latest_release_manifest(
    client: AsyncClient, tmp_path, monkeypatch
) -> None:  # noqa: ANN001
    manifest = {
        "version": "1.2.0",
        "notes": "修复与改进",
        "published_at": "2026-12-01T00:00:00Z",
        "minimum_os": "13.0",
        "platforms": {
            "macos-arm64": {
                "url": "https://example.com/app.dmg",
                "sha256": "abc",
                "size": 123,
            }
        },
    }
    path = tmp_path / "releases.json"
    path.write_text(json.dumps(manifest))
    monkeypatch.setattr(settings, "releases_manifest_path", path)

    latest = await client.get("/api/v1/releases/latest?platform=macos&arch=arm64")
    assert latest.status_code == 200, latest.text
    assert latest.json()["version"] == "1.2.0"
    assert latest.json()["url"].endswith("app.dmg")

    missing = await client.get("/api/v1/releases/latest?platform=macos&arch=x86_64")
    assert missing.status_code == 404
