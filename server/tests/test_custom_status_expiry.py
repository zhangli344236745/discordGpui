from datetime import timedelta

from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal, utcnow
from app.models import GatewayEvent, User
from app.services import status_expiry


async def make_friends(client: AsyncClient, world: dict) -> None:
    bob_user = world["bob_user"]
    sent = await client.post(
        "/api/v1/friends/requests",
        headers=world["alice"],
        json={"username": bob_user["username"], "tag": bob_user["tag"]},
    )
    assert sent.status_code == 201, sent.text
    accepted = await client.post(
        f"/api/v1/friends/requests/{sent.json()['id']}/accept", headers=world["bob"]
    )
    assert accepted.status_code == 200, accepted.text


async def test_custom_status_duration_api(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]

    saved = await client.patch(
        "/api/v1/users/@me",
        headers=alice,
        json={"custom_status": "忙", "custom_status_duration_minutes": 60},
    )
    assert saved.status_code == 200, saved.text
    assert saved.json()["custom_status"] == "忙"
    assert saved.json()["custom_status_expires_at"] is not None

    permanent = await client.patch(
        "/api/v1/users/@me",
        headers=alice,
        json={"custom_status_duration_minutes": 0},
    )
    assert permanent.status_code == 200, permanent.text
    assert permanent.json()["custom_status"] == "忙"
    assert permanent.json()["custom_status_expires_at"] is None

    too_long = await client.patch(
        "/api/v1/users/@me",
        headers=alice,
        json={"custom_status_duration_minutes": 10081},
    )
    assert too_long.status_code == 422

    cleared = await client.patch(
        "/api/v1/users/@me", headers=alice, json={"custom_status": ""}
    )
    assert cleared.json()["custom_status_expires_at"] is None


async def test_expired_status_is_masked_and_cleared(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    bob = world["bob"]
    alice_id = world["alice_user"]["id"]
    await make_friends(client, world)

    saved = await client.patch(
        "/api/v1/users/@me",
        headers=alice,
        json={"custom_status": "出去吃饭", "custom_status_duration_minutes": 30},
    )
    assert saved.status_code == 200, saved.text

    friends = (await client.get("/api/v1/friends", headers=bob)).json()
    assert friends[0]["custom_status"] == "出去吃饭"

    # 手动把过期时间调到过去：读取先按过期屏蔽，再由扫描器落库清除。
    async with SessionLocal() as db:
        user = await db.get(User, alice_id)
        user.custom_status_expires_at = utcnow() - timedelta(minutes=1)
        await db.commit()

    masked = (await client.get("/api/v1/friends", headers=bob)).json()
    assert masked[0]["custom_status"] == ""

    cleared = await status_expiry.run_once()
    assert cleared >= 1

    me = (await client.get("/api/v1/users/@me", headers=alice)).json()
    assert me["custom_status"] == ""
    assert me["custom_status_expires_at"] is None

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(
                    GatewayEvent.event.in_(
                        ["CUSTOM_STATUS_CLEARED", "PRESENCE_UPDATE"]
                    )
                )
            )
        ).all()
    assert any(
        row.event == "CUSTOM_STATUS_CLEARED"
        and row.scope_kind == "user"
        and row.scope_id == alice_id
        for row in rows
    )
    assert any(
        row.event == "PRESENCE_UPDATE"
        and row.scope_kind == "user"
        and row.scope_id == world["bob_user"]["id"]
        and row.payload.get("custom_status") == ""
        for row in rows
    )
