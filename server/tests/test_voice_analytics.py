from datetime import UTC, datetime, timedelta
from types import SimpleNamespace

from httpx import AsyncClient

from app.api.v1.voice import _peak_concurrency
from tests.conftest import auth_headers, create_server


async def test_voice_session_recorded_and_aggregated(client: AsyncClient) -> None:
    headers = await auth_headers(client)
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
    assert data["channels"]
    assert data["channels"][0]["name"] == voice["name"]
    assert data["daily"]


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
