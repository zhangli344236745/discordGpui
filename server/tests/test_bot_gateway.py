import json
from collections.abc import Awaitable, Callable

from httpx import AsyncClient
from sqlalchemy import func, select
from starlette.websockets import WebSocketDisconnect

from app.config import settings
from app.db import SessionLocal
from app.models import GatewayEvent
from app.realtime import bot_gateway
from app.realtime.bus import bus
from tests.conftest import auth_headers, create_server, first_channel


class FakeWebSocket:
    def __init__(
        self,
        uplink: list[str] | None = None,
        on_receive: Callable[[], Awaitable[None]] | None = None,
    ) -> None:
        self.uplink = list(uplink or [])
        self.on_receive = on_receive
        self.sent: list[dict] = []
        self.accepted = False
        self.closed: tuple[int, str | None] | None = None

    async def accept(self) -> None:
        self.accepted = True

    async def send_text(self, text: str) -> None:
        self.sent.append(json.loads(text))

    async def receive_text(self) -> str:
        if self.on_receive is not None:
            callback, self.on_receive = self.on_receive, None
            await callback()
        if self.uplink:
            return self.uplink.pop(0)
        raise WebSocketDisconnect()

    async def close(self, code: int = 1000, reason: str | None = None) -> None:
        self.closed = (code, reason)


async def _publish_app(client: AsyncClient, name: str, permissions: list[str]) -> dict:
    owner = await auth_headers(client, f"{name}-owner@example.com")
    reviewer = await auth_headers(client, f"{name}-reviewer@example.com")
    original = settings.platform_admin_emails
    settings.platform_admin_emails = f"{name}-reviewer@example.com"
    try:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": name,
                "description": "用于 Bot Gateway 测试的示例应用，描述长度需要超过二十个字",
                "category": "utility",
                "permissions": permissions,
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert app["permissions"] == permissions, app
        assert (
            await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        ).status_code == 200
        assert (
            await client.post(
                f"/api/v1/admin/bot-apps/{app['id']}/review",
                headers=reviewer,
                json={"decision": "approve"},
            )
        ).status_code == 200
        return {**app, "owner": owner}
    finally:
        settings.platform_admin_emails = original


async def _install_token(
    client: AsyncClient, app: dict, server_id: str, admin: dict
) -> str:
    installed = await client.post(
        f"/api/v1/apps/{app['id']}/install/{server_id}", headers=admin
    )
    assert installed.status_code == 200, installed.text
    rotated = await client.post(
        f"/api/v1/apps/{app['id']}/installations/{server_id}/token", headers=app["owner"]
    )
    assert rotated.status_code == 200, rotated.text
    return rotated.json()["token"]


async def _cursor() -> str:
    async with SessionLocal() as db:
        return await db.scalar(select(func.max(GatewayEvent.id))) or "0"


async def test_bot_gateway_replays_channel_events_and_pings(client: AsyncClient) -> None:
    admin = await auth_headers(client, "bot-gw-admin@example.com")
    server = await create_server(client, admin, "Bot 网关服")
    app = await _publish_app(client, "gateway-app", ["VIEW_CHANNEL"])
    token = await _install_token(client, app, server["id"], admin)

    await first_channel(client, admin, server["id"])
    me = (await client.get("/api/v1/users/@me", headers=admin)).json()
    cursor = await _cursor()
    renamed = await client.patch(
        f"/api/v1/servers/{server['id']}/members/{me['id']}",
        headers=admin,
        json={"nickname": "网关管理员"},
    )
    assert renamed.status_code == 200, renamed.text

    ws = FakeWebSocket([json.dumps({"op": "PING", "d": {"t": 42}})])
    await bot_gateway.bot_gateway(ws, token=token, since=cursor, intents="")

    assert ws.accepted
    events = [item["event"] for item in ws.sent]
    assert "MEMBER_UPDATE" in events
    assert "READY" not in events
    pong = next(item for item in ws.sent if item["event"] == "PONG")
    assert pong["data"]["t"] == 42
    assert ws.closed == (1000, None)


async def test_bot_gateway_live_events_respect_permissions_and_intents(
    client: AsyncClient,
) -> None:
    admin = await auth_headers(client, "bot-gw-admin2@example.com")
    server = await create_server(client, admin, "Bot 网关过滤服")
    channel = await first_channel(client, admin, server["id"])

    viewer = await _publish_app(client, "gateway-viewer", ["VIEW_CHANNEL"])
    viewer_token = await _install_token(client, viewer, server["id"], admin)

    async def emit_message() -> None:
        await bus.to_server(
            server["id"],
            "MESSAGE_CREATE",
            {"id": "m-live", "channel_id": channel["id"], "content": "live"},
        )

    ws = FakeWebSocket(on_receive=emit_message)
    await bot_gateway.bot_gateway(ws, token=viewer_token, since="", intents="")
    assert "READY" in [item["event"] for item in ws.sent]
    assert "MESSAGE_CREATE" not in [item["event"] for item in ws.sent]

    reader = await _publish_app(
        client, "gateway-reader", ["VIEW_CHANNEL", "READ_MESSAGE_HISTORY"]
    )
    token = await _install_token(client, reader, server["id"], admin)
    ws = FakeWebSocket(on_receive=emit_message)
    await bot_gateway.bot_gateway(ws, token=token, since="", intents="")
    assert "MESSAGE_CREATE" in [item["event"] for item in ws.sent]

    ws = FakeWebSocket(on_receive=emit_message)
    await bot_gateway.bot_gateway(ws, token=token, since="", intents="CHANNEL_CREATE")
    assert "MESSAGE_CREATE" not in [item["event"] for item in ws.sent]


async def test_bot_gateway_rejects_bad_token_and_scope() -> None:
    ws = FakeWebSocket()
    await bot_gateway.bot_gateway(ws, token="bad-token", since="", intents="")
    assert not ws.accepted
    assert ws.closed == (4001, "unauthorized")

    permissions = {"READ_MESSAGE_HISTORY"}
    assert "MESSAGE_CREATE" in bot_gateway.allowed_events(permissions, "")
    assert "MESSAGE_CREATE" not in bot_gateway.allowed_events({"SEND_MESSAGES"}, "")
    assert bot_gateway.allowed_events(permissions, "CHANNEL_CREATE") == set()
