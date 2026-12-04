import json

from httpx import AsyncClient

from app.db import SessionLocal
from app.ids import new_id
from app.models import EventSubscription, GatewayEvent
from app.services import event_delivery
from tests.conftest import auth_headers, create_server


async def test_event_subscription_crud_and_delivery(client: AsyncClient) -> None:
    owner = await auth_headers(client, "eventsub-owner@example.com")
    server = await create_server(client, owner, "订阅服")
    created = await client.post(
        f"/api/v1/servers/{server['id']}/event-subscriptions",
        headers=owner,
        json={
            "url": "https://example.com/hook",
            "secret": "0123456789abcdef",
            "events": ["MESSAGE_CREATE"],
        },
    )
    assert created.status_code == 201, created.text
    sub_id = created.json()["id"]
    listed = await client.get(
        f"/api/v1/servers/{server['id']}/event-subscriptions", headers=owner
    )
    assert [item["id"] for item in listed.json()["items"]] == [sub_id]

    event_id = new_id()
    async with SessionLocal() as db:
        db.add(
            GatewayEvent(
                id=event_id,
                scope_kind="server",
                scope_id=server["id"],
                event="MESSAGE_CREATE",
                payload={"message_id": "m1"},
            )
        )
        await db.commit()

    sent = []

    async def fake_send(url: str, body: str, secret: str, event: str):
        sent.append(json.loads(body))
        return 200, ""

    original = event_delivery._send
    event_delivery._send = fake_send
    try:
        assert await event_delivery.deliver_due() >= 1
    finally:
        event_delivery._send = original
    assert sent[-1]["event"] == "MESSAGE_CREATE"
    assert sent[-1]["data"]["message_id"] == "m1"
    async with SessionLocal() as db:
        row = await db.get(EventSubscription, sub_id)
        assert row.last_event_id == event_id
        assert row.last_status == 200

    deleted = await client.delete(
        f"/api/v1/servers/{server['id']}/event-subscriptions/{sub_id}", headers=owner
    )
    assert deleted.status_code == 204
