from datetime import timedelta

from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import ServerMember, User
from tests.conftest import auth_headers, create_server, first_channel, me, register


async def _member(client: AsyncClient, email: str, server_id: str) -> tuple[dict, dict]:
    tokens = await register(client, email)
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    user = await me(client, headers)
    async with SessionLocal() as db:
        db.add(ServerMember(server_id=server_id, user_id=user["id"]))
        await db.commit()
    return headers, user


async def test_verification_level_blocks_unverified_and_new_accounts(
    client: AsyncClient,
) -> None:
    owner = await auth_headers(client, "verify-owner@example.com")
    server = await create_server(client, owner, "验证服")
    channel = await first_channel(client, owner, server["id"])
    member, member_me = await _member(client, "verify-member@example.com", server["id"])

    patched = await client.patch(
        f"/api/v1/servers/{server['id']}",
        headers=owner,
        json={"verification_level": 1},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["verification_level"] == 1

    blocked = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "未验证"},
    )
    assert blocked.status_code == 403, blocked.text

    async with SessionLocal() as db:
        user = await db.scalar(select(User).where(User.id == member_me["id"]))
        assert user is not None
        user.email_verified = True
        await db.commit()

    allowed = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "已验证"},
    )
    assert allowed.status_code == 201, allowed.text

    await client.patch(
        f"/api/v1/servers/{server['id']}",
        headers=owner,
        json={"verification_level": 2},
    )
    too_new = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "账号太新"},
    )
    assert too_new.status_code == 403, too_new.text

    async with SessionLocal() as db:
        user = await db.scalar(select(User).where(User.id == member_me["id"]))
        assert user is not None
        user.created_at = utcnow() - timedelta(minutes=30)
        await db.commit()

    old_enough = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=member,
        json={"content": "账号已满 5 分钟"},
    )
    assert old_enough.status_code == 201, old_enough.text
