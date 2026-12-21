import time
from datetime import timedelta

from httpx import AsyncClient

from app.db import SessionLocal
from app.models import Attachment, ScheduledMessage
from app.services import scheduled_messages
from app.services.storage import storage
from tests.conftest import auth_headers, me, register


async def _create(client: AsyncClient, headers: dict, channel_id: str, content: str) -> dict:
    resp = await client.post(
        "/api/v1/scheduled-messages",
        headers=headers,
        json={
            "kind": "channel",
            "target_id": channel_id,
            "content": content,
            "send_at": int(time.time()) + 600,
        },
    )
    assert resp.status_code == 201, resp.text
    return resp.json()


async def test_schedule_list_cancel_and_deliver(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    created = await _create(client, alice, channel_id, "十分钟后提醒")
    assert created["status"] == "pending"
    assert created["kind"] == "channel"
    assert created["content"] == "十分钟后提醒"

    listed = await client.get(
        "/api/v1/scheduled-messages",
        headers=alice,
        params={"kind": "channel", "target_id": channel_id},
    )
    assert listed.status_code == 200, listed.text
    assert [item["id"] for item in listed.json()["items"]] == [created["id"]]

    canceled = await client.delete(
        f"/api/v1/scheduled-messages/{created['id']}", headers=alice
    )
    assert canceled.status_code == 204
    after = await client.get(
        "/api/v1/scheduled-messages",
        headers=alice,
        params={"kind": "channel", "target_id": channel_id},
    )
    assert after.json()["items"] == []

    deliver = await _create(client, alice, channel_id, "到点自动发送")
    async with SessionLocal() as db:
        row = await db.get(ScheduledMessage, deliver["id"])
        assert row is not None
        row.send_at = scheduled_messages.utcnow() - timedelta(seconds=5)
        await db.commit()

    count = await scheduled_messages.deliver_due()
    assert count == 1
    async with SessionLocal() as db:
        row = await db.get(ScheduledMessage, deliver["id"])
        assert row is not None
        assert row.status == "sent"
        assert row.sent_message_id
    messages = await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)
    assert any(item["content"] == "到点自动发送" for item in messages.json()["items"])

    # 重复投递不产生第二条消息。
    assert await scheduled_messages.deliver_due() == 0
    again = await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)
    assert sum(1 for item in again.json()["items"] if item["content"] == "到点自动发送") == 1


async def test_schedule_validation_and_permissions(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    outsider = await auth_headers(client, "schedule-outsider@example.com")

    too_soon = await client.post(
        "/api/v1/scheduled-messages",
        headers=alice,
        json={
            "kind": "channel",
            "target_id": channel_id,
            "content": "太早",
            "send_at": int(time.time()) + 2,
        },
    )
    assert too_soon.status_code == 400

    empty = await client.post(
        "/api/v1/scheduled-messages",
        headers=alice,
        json={
            "kind": "channel",
            "target_id": channel_id,
            "content": "   ",
            "send_at": int(time.time()) + 600,
        },
    )
    assert empty.status_code == 400

    denied = await client.post(
        "/api/v1/scheduled-messages",
        headers=outsider,
        json={
            "kind": "channel",
            "target_id": channel_id,
            "content": "越权",
            "send_at": int(time.time()) + 600,
        },
    )
    assert denied.status_code == 404

    created = await _create(client, alice, channel_id, "只有作者能取消")
    cancel_by_other = await client.delete(
        f"/api/v1/scheduled-messages/{created['id']}", headers=outsider
    )
    assert cancel_by_other.status_code == 404


async def test_schedule_dm_and_group(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    dm_id = world["dm_id"]
    dm_scheduled = await client.post(
        "/api/v1/scheduled-messages",
        headers=alice,
        json={
            "kind": "dm",
            "target_id": dm_id,
            "content": "私信定时",
            "send_at": int(time.time()) + 600,
        },
    )
    assert dm_scheduled.status_code == 201, dm_scheduled.text

    alice_me = await me(client, alice)
    bob_tokens = await register(client, "sched-group-bob@example.com")
    bob = {"Authorization": f"Bearer {bob_tokens['access_token']}"}
    bob_me = await me(client, bob)
    group = await client.post(
        "/api/v1/group-dms",
        headers=alice,
        json={"name": "定时群", "member_ids": [bob_me["id"]]},
    )
    group_id = group.json()["id"]
    group_scheduled = await client.post(
        "/api/v1/scheduled-messages",
        headers=alice,
        json={
            "kind": "group",
            "target_id": group_id,
            "content": "群组定时",
            "send_at": int(time.time()) + 600,
        },
    )
    assert group_scheduled.status_code == 201, group_scheduled.text
    assert group.json()["owner_id"] == alice_me["id"]


async def test_schedule_with_attachment(client: AsyncClient, world: dict) -> None:
    from app.ids import new_id

    alice = world["alice"]
    channel_id = world["channel"]["id"]
    user = await me(client, alice)
    storage.save(f"{user['id']}/scheduled.txt", b"hello")
    async with SessionLocal() as db:
        row = Attachment(
            id=new_id(),
            owner_id=user["id"],
            filename="scheduled.txt",
            mime="text/plain",
            size=5,
            storage_key=f"{user['id']}/scheduled.txt",
            uploaded=True,
        )
        db.add(row)
        await db.commit()
        attachment_id = row.id

    created = await client.post(
        "/api/v1/scheduled-messages",
        headers=alice,
        json={
            "kind": "channel",
            "target_id": channel_id,
            "content": "带附件",
            "attachment_ids": [attachment_id],
            "send_at": int(time.time()) + 600,
        },
    )
    assert created.status_code == 201, created.text
    assert created.json()["attachment_ids"] == [attachment_id]
    async with SessionLocal() as db:
        row = await db.get(ScheduledMessage, created.json()["id"])
        row.send_at = scheduled_messages.utcnow() - timedelta(seconds=5)
        await db.commit()
    assert await scheduled_messages.deliver_due() == 1
    messages = await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)
    sent = next(item for item in messages.json()["items"] if item["content"] == "带附件")
    assert [item["filename"] for item in sent["attachments"]] == ["scheduled.txt"]


async def test_schedule_patch_content_and_permissions(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    outsider = await auth_headers(client, "schedule-patcher@example.com")
    created = await _create(client, alice, channel_id, "原始定时内容")

    patched = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"content": "  修改后的定时内容  "},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["content"] == "修改后的定时内容"

    listed = await client.get(
        "/api/v1/scheduled-messages",
        headers=alice,
        params={"kind": "channel", "target_id": channel_id},
    )
    assert listed.json()["items"][0]["content"] == "修改后的定时内容"

    empty = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"content": "   "},
    )
    assert empty.status_code == 400

    denied = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=outsider,
        json={"content": "越权修改"},
    )
    assert denied.status_code == 404

    missing = await client.patch(
        "/api/v1/scheduled-messages/missing", headers=alice, json={"content": "x"}
    )
    assert missing.status_code == 404

    canceled = await client.delete(
        f"/api/v1/scheduled-messages/{created['id']}", headers=alice
    )
    assert canceled.status_code == 204
    after_cancel = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"content": "取消后修改"},
    )
    assert after_cancel.status_code == 409


async def test_schedule_patch_reschedule_bounds(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    created = await _create(client, alice, channel_id, "改期测试")
    later = int(time.time()) + 1200
    moved = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"send_at": later},
    )
    assert moved.status_code == 200, moved.text
    assert moved.json()["send_at"] == later
    assert moved.json()["content"] == "改期测试"

    too_soon = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"send_at": int(time.time()) + 2},
    )
    assert too_soon.status_code == 400
    too_far = await client.patch(
        f"/api/v1/scheduled-messages/{created['id']}",
        headers=alice,
        json={"send_at": int(time.time()) + 31 * 24 * 3600},
    )
    assert too_far.status_code == 400
    listed = await client.get(
        "/api/v1/scheduled-messages",
        headers=alice,
        params={"kind": "channel", "target_id": channel_id},
    )
    assert listed.json()["items"][0]["send_at"] == later
