from httpx import AsyncClient

from tests.conftest import auth_headers


async def test_support_ticket_create_and_list(client: AsyncClient) -> None:
    headers = await auth_headers(client, "support@example.com")
    created = await client.post(
        "/api/v1/support/tickets",
        headers=headers,
        json={
            "category": "bug",
            "subject": "消息发送失败",
            "body": "点击发送后一直显示发送中。",
        },
    )
    assert created.status_code == 201, created.text
    ticket = created.json()
    assert ticket["status"] == "open"
    assert ticket["subject"] == "消息发送失败"

    listed = await client.get("/api/v1/support/tickets", headers=headers)
    assert listed.status_code == 200
    assert [row["id"] for row in listed.json()] == [ticket["id"]]


async def test_public_status_components(client: AsyncClient) -> None:
    status = await client.get("/api/v1/status")
    assert status.status_code == 200, status.text
    body = status.json()
    assert body["status"] == "operational"
    keys = {item["key"] for item in body["components"]}
    assert {"api", "database", "realtime", "voice", "media"} <= keys
