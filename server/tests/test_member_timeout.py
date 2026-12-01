from httpx import AsyncClient

from app.db import SessionLocal
from app.models import ServerMember
from tests.conftest import auth_headers, create_server, first_channel, me, register


async def _member(client: AsyncClient, email: str, server_id: str) -> tuple[dict, dict]:
    tokens = await register(client, email)
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    user = await me(client, headers)
    async with SessionLocal() as db:
        db.add(ServerMember(server_id=server_id, user_id=user["id"]))
        await db.commit()
    return headers, user


async def test_member_timeout_blocks_messages_and_can_be_cleared(
    client: AsyncClient,
) -> None:
    owner = await auth_headers(client, "timeout-owner@example.com")
    server = await create_server(client, owner, "禁言服")
    channel = await first_channel(client, owner, server["id"])
    member, member_me = await _member(client, "timeout-member@example.com", server["id"])

    before = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "正常发言"},
    )
    assert before.status_code == 201, before.text

    timed = await client.patch(
        f"/api/v1/servers/{server['id']}/members/{member_me['id']}/timeout",
        headers=owner,
        json={"minutes": 10, "reason": "刷屏"},
    )
    assert timed.status_code == 200, timed.text
    assert timed.json()["timeout_until"] is not None

    blocked = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "禁言中"},
    )
    assert blocked.status_code == 403, blocked.text
    assert blocked.json()["error"]["field"] == "timeout"

    members = await client.get(
        f"/api/v1/servers/{server['id']}/members", headers=owner
    )
    row = next(item for item in members.json() if item["user_id"] == member_me["id"])
    assert row["timeout_until"] is not None
    assert row["timeout_reason"] == "刷屏"

    cleared = await client.patch(
        f"/api/v1/servers/{server['id']}/members/{member_me['id']}/timeout",
        headers=owner,
        json={"minutes": None},
    )
    assert cleared.status_code == 200
    assert cleared.json()["timeout_until"] is None

    allowed = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "解除后可发言"},
    )
    assert allowed.status_code == 201, allowed.text
