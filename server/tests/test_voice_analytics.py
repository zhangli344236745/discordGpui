from httpx import AsyncClient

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
    assert data["channels"]
    assert data["channels"][0]["name"] == voice["name"]
    assert data["daily"]
