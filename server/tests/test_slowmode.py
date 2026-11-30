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


async def test_slowmode_blocks_repeated_member_messages(client: AsyncClient) -> None:
    owner = await auth_headers(client, "slow-owner@example.com")
    server = await create_server(client, owner, "慢速服")
    channel = await first_channel(client, owner, server["id"])
    member, _user = await _member(client, "slow-member@example.com", server["id"])

    patched = await client.patch(
        f"/api/v1/channels/{channel['id']}",
        headers=owner,
        json={"slowmode_seconds": 60},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["slowmode_seconds"] == 60

    first = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "第一条"},
    )
    assert first.status_code == 201, first.text
    blocked = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "太快了"},
    )
    assert blocked.status_code == 429, blocked.text
    assert int(blocked.headers["retry-after"]) >= 1

    # 管理员拥有 MANAGE_CHANNELS，不受慢速模式限制
    for content in ("管理员 1", "管理员 2"):
        sent = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers=owner,
            json={"content": content},
        )
        assert sent.status_code == 201, sent.text
