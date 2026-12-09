from datetime import UTC, datetime, timedelta
from types import SimpleNamespace

from httpx import AsyncClient

from app.api.v1.voice import _peak_concurrency
from tests.conftest import auth_headers, create_server


async def test_voice_session_recorded_and_aggregated(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    me = (await client.get("/api/v1/users/@me", headers=headers)).json()
    server = await create_server(client, headers, "语音统计")
    tree = (await client.get(f"/api/v1/servers/{server['id']}/channels", headers=headers)).json()
    voice = next(channel for channel in tree["channels"] if channel["kind"] == "voice")

    joined = await client.post(
        f"/api/v1/channels/{voice['id']}/voice/join", headers=headers
    )
    assert joined.status_code == 200, joined.text
    left = await client.post(
        f"/api/v1/channels/{voice['id']}/voice/leave", headers=headers
    )
    assert left.status_code == 204, left.text

    analytics = await client.get(
        f"/api/v1/servers/{server['id']}/voice/analytics?days=7", headers=headers
    )
    assert analytics.status_code == 200, analytics.text
    data = analytics.json()
    assert data["days"] == 7
    assert data["totals"]["sessions"] >= 1
    assert data["totals"]["seconds"] >= 0
    assert data["totals"]["unique_users"] == 1
    assert data["totals"]["peak_concurrency"] == 1
    assert data["top_users"]
    assert data["top_users"][0]["sessions"] == 1
    assert data["recent_sessions"]
    recent = data["recent_sessions"][0]
    assert recent["user_id"] == me["id"]
    assert recent["name"] == me["display_name"]
    assert recent["channel_id"] == voice["id"]
    assert recent["channel_name"] == voice["name"]
    assert recent["left_at"] >= recent["joined_at"]
    assert recent["duration_secs"] >= 0
    assert data["channels"]
    assert data["channels"][0]["name"] == voice["name"]
    assert data["top_users"][0]["user_id"] == me["id"]
    assert data["daily"]

    filtered = await client.get(
        f"/api/v1/servers/{server['id']}/voice/analytics?days=7"
        f"&channel_id={voice['id']}&user_id={me['id']}",
        headers=headers,
    )
    assert filtered.status_code == 200, filtered.text
    filtered_data = filtered.json()
    assert filtered_data["totals"]["sessions"] >= 1
    assert filtered_data["totals"]["peak_concurrency"] == 1
    assert len(filtered_data["channels"]) == 1
    assert filtered_data["channels"][0]["channel_id"] == voice["id"]
    assert len(filtered_data["top_users"]) == 1
    assert filtered_data["top_users"][0]["user_id"] == me["id"]
    assert len(filtered_data["recent_sessions"]) == filtered_data["totals"]["sessions"]

    text = next(channel for channel in tree["channels"] if channel["kind"] == "text")
    empty = await client.get(
        f"/api/v1/servers/{server['id']}/voice/analytics?days=7&channel_id={text['id']}",
        headers=headers,
    )
    assert empty.status_code == 200, empty.text
    empty_data = empty.json()
    assert empty_data["totals"] == {
        "sessions": 0,
        "seconds": 0,
        "unique_users": 0,
        "average_seconds": 0,
        "peak_concurrency": 0,
    }
    assert empty_data["daily"] == []
    assert empty_data["channels"] == []
    assert empty_data["top_users"] == []
    assert empty_data["recent_sessions"] == []


def test_peak_concurrency_handles_overlap_and_handoff() -> None:
    start = datetime(2026, 12, 9, 12, 0, tzinfo=UTC)

    def row(offset_minutes: int, duration_minutes: int) -> SimpleNamespace:
        joined = start + timedelta(minutes=offset_minutes)
        return SimpleNamespace(
            joined_at=joined,
            left_at=joined + timedelta(minutes=duration_minutes),
        )

    assert _peak_concurrency([]) == 0
    # 单人会话语义：0-10 与 10-20 交接不应计为 2 人。
    assert _peak_concurrency([row(0, 10), row(10, 10)]) == 1
    # 0-10、5-15、12-20：峰值 2 人。
    assert _peak_concurrency([row(0, 10), row(5, 10), row(12, 8)]) == 2


async def test_voice_sessions_pagination_and_bounds(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    server = await create_server(client, headers, "语音分页")
    tree = (await client.get(f"/api/v1/servers/{server['id']}/channels", headers=headers)).json()
    voice = next(channel for channel in tree["channels"] if channel["kind"] == "voice")
    text = next(channel for channel in tree["channels"] if channel["kind"] == "text")

    joined = await client.post(
        f"/api/v1/channels/{voice['id']}/voice/join", headers=headers
    )
    assert joined.status_code == 200, joined.text
    left = await client.post(
        f"/api/v1/channels/{voice['id']}/voice/leave", headers=headers
    )
    assert left.status_code == 204, left.text

    base = f"/api/v1/servers/{server['id']}/voice/analytics/sessions"
    first = await client.get(f"{base}?days=7&limit=1&offset=0", headers=headers)
    assert first.status_code == 200, first.text
    page = first.json()
    assert page["total"] >= 1
    assert page["limit"] == 1
    assert page["offset"] == 0
    assert len(page["items"]) == 1
    assert page["items"][0]["channel_name"] == voice["name"]

    beyond = await client.get(f"{base}?days=7&limit=1&offset=1", headers=headers)
    assert beyond.status_code == 200, beyond.text
    assert beyond.json()["items"] == []

    clamped = await client.get(f"{base}?days=7&limit=999&offset=-5", headers=headers)
    assert clamped.status_code == 200, clamped.text
    assert clamped.json()["limit"] == 50
    assert clamped.json()["offset"] == 0

    filtered = await client.get(
        f"{base}?days=7&channel_id={text['id']}", headers=headers
    )
    assert filtered.status_code == 200, filtered.text
    assert filtered.json()["total"] == 0
    assert filtered.json()["items"] == []
