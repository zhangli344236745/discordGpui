from httpx import AsyncClient

from app.config import settings
from tests.conftest import auth_headers, create_server, first_channel


async def test_admin_overview_metrics(client: AsyncClient) -> None:
    admin = await auth_headers(client, "ops-admin@example.com")
    other = await auth_headers(client, "ops-other@example.com")
    server = await create_server(client, admin, "运营看板服")
    channel = await first_channel(client, admin, server["id"])
    for index in range(2):
        sent = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers=admin,
            json={"content": f"运营消息 {index}"},
        )
        assert sent.status_code == 201, sent.text

    original = settings.platform_admin_emails
    settings.platform_admin_emails = "ops-admin@example.com"
    try:
        response = await client.get("/api/v1/admin/overview?days=7", headers=admin)
        assert response.status_code == 200, response.text
        data = response.json()
        assert data["days"] == 7
        assert data["total_users"] >= 2
        assert data["total_servers"] >= 1
        assert data["messages"] >= 2
        assert data["active_users"] >= 1
        assert len(data["daily"]) == 7
        assert sum(item["messages"] for item in data["daily"]) == data["messages"]
        assert any(row["server_id"] == server["id"] for row in data["top_servers"])
        assert data["storage_bytes"] >= 0

        denied = await client.get("/api/v1/admin/overview?days=7", headers=other)
        assert denied.status_code == 403

        month = await client.get("/api/v1/admin/overview?days=30", headers=admin)
        assert month.status_code == 200
        assert len(month.json()["daily"]) == 30
        bad = await client.get("/api/v1/admin/overview?days=0", headers=admin)
        assert bad.status_code == 422
    finally:
        settings.platform_admin_emails = original
