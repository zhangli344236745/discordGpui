from httpx import AsyncClient
from sqlalchemy import select

from app.db import SessionLocal
from app.models import MemberRole, Role, ServerMember
from tests.conftest import create_server


async def _add_member(world: dict, user_id: str) -> None:
    server_id = world["server"]["id"]
    async with SessionLocal() as db:
        if await db.get(ServerMember, (server_id, user_id)) is None:
            db.add(ServerMember(server_id=server_id, user_id=user_id, nickname=""))
        everyone = await db.scalar(select(Role).where(Role.server_id == server_id, Role.is_everyone.is_(True)))
        if everyone is not None and await db.get(MemberRole, (server_id, user_id, everyone.id)) is None:
            db.add(MemberRole(server_id=server_id, user_id=user_id, role_id=everyone.id))
        await db.commit()


async def test_automod_rules_block_warn_and_test(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    block_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "拦截坏词", "action": "block", "keywords": ["坏词", "违禁", "坏词"]},
    )
    assert block_rule.status_code == 201, block_rule.text
    assert block_rule.json()["keywords"] == ["坏词", "违禁"]
    block_id = block_rule.json()["id"]

    warn_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "广告警告", "action": "warn", "keywords": ["广告"]},
    )
    assert warn_rule.status_code == 201
    warn_id = warn_rule.json()["id"]

    blocked = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "这里有坏词"}
    )
    assert blocked.status_code == 422
    error = blocked.json()["error"]
    assert error["code"] == "AUTOMOD_BLOCKED"
    assert error["rule_id"] == block_id and error["matched_keyword"] == "坏词"

    warned = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "这是广告"}
    )
    assert warned.status_code == 201, warned.text
    assert warned.json()["warnings"][0]["keyword"] == "广告"

    history = (await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)).json()
    assert all("坏词" not in item["content"] for item in history["items"])

    # 编辑命中：原正文与版本不变
    benign = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "正常消息"}
    )
    message_id = benign.json()["id"]
    edited = await client.patch(
        f"/api/v1/messages/{message_id}", headers=alice, json={"content": "改成坏词"}
    )
    assert edited.status_code == 422
    current = (await client.get(f"/api/v1/messages/{message_id}", headers=alice)).json()
    assert current["content"] == "正常消息"

    before = len((await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)).json()["items"])
    tested = await client.post(
        f"/api/v1/servers/{server_id}/automod/test", headers=alice, json={"content": "坏词和广告"}
    )
    assert tested.status_code == 200
    assert tested.json()["blocked"] is True
    assert {m["keyword"] for m in tested.json()["matches"]} == {"坏词", "广告"}
    after = len((await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)).json()["items"])
    assert before == after

    disabled = await client.patch(f"/api/v1/automod/rules/{block_id}", headers=alice, json={"enabled": False})
    assert disabled.status_code == 200 and disabled.json()["enabled"] is False
    assert (
        await client.post(f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "坏词又来了"})
    ).status_code == 201

    empty = await client.patch(f"/api/v1/automod/rules/{warn_id}", headers=alice, json={"keywords": ["  "]})
    assert empty.status_code == 400

    rules = (await client.get(f"/api/v1/servers/{server_id}/automod/rules", headers=alice)).json()
    assert {r["id"] for r in rules} == {block_id, warn_id}

    deleted = await client.delete(f"/api/v1/automod/rules/{warn_id}", headers=alice)
    assert deleted.status_code == 200
    assert warn_id not in {
        r["id"] for r in (await client.get(f"/api/v1/servers/{server_id}/automod/rules", headers=alice)).json()
    }


async def test_automod_link_and_mention_rules(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    link_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "允许外部链接",
            "action": "block",
            "trigger": "link",
            "allow_domains": ["https://example.com/path", "docs.example.org"],
        },
    )
    assert link_rule.status_code == 201, link_rule.text
    assert link_rule.json()["allow_domains"] == ["example.com", "docs.example.org"]

    allowed = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "看 https://example.com/a 和 https://sub.docs.example.org/b"},
    )
    assert allowed.status_code == 201, allowed.text

    denied = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "看 https://evil.example.net/x"},
    )
    assert denied.status_code == 422
    assert denied.json()["error"]["matched_keyword"] == "https://evil.example.net/x"

    mention_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "提及刷屏",
            "action": "warn",
            "trigger": "mention_spam",
            "mention_limit": 3,
        },
    )
    assert mention_rule.status_code == 201, mention_rule.text

    spam = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "@a @b @c 快来看"},
    )
    assert spam.status_code == 201, spam.text
    assert "3 次提及" in spam.json()["warnings"][0]["keyword"]

    normal = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "@a @b 正常聊天"},
    )
    assert normal.status_code == 201 and not normal.json()["warnings"]

    spam_limit = await client.patch(
        f"/api/v1/automod/rules/{mention_rule.json()['id']}",
        headers=alice,
        json={"mention_limit": 4},
    )
    assert spam_limit.status_code == 200
    assert spam_limit.json()["mention_limit"] == 4


async def test_automod_message_rate_rule(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]

    rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "消息频率",
            "action": "block",
            "trigger": "rate",
            "rate_limit": 2,
            "rate_window_seconds": 60,
        },
    )
    assert rule.status_code == 201, rule.text
    assert rule.json()["rate_limit"] == 2
    assert rule.json()["rate_window_seconds"] == 60

    first = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "第一条"}
    )
    assert first.status_code == 201, first.text
    second = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "第二条"}
    )
    assert second.status_code == 201, second.text
    blocked = await client.post(
        f"/api/v1/channels/{channel_id}/messages", headers=alice, json={"content": "第三条"}
    )
    assert blocked.status_code == 422
    assert "上限 2" in blocked.json()["error"]["matched_keyword"]

    # 编辑不受频率规则影响
    edited = await client.patch(
        f"/api/v1/messages/{first.json()['id']}",
        headers=alice,
        json={"content": "编辑后的第一条"},
    )
    assert edited.status_code == 200, edited.text

    # 试跑没有作者上下文，不执行频率规则
    tested = await client.post(
        f"/api/v1/servers/{server_id}/automod/test", headers=alice, json={"content": "试跑"}
    )
    assert tested.status_code == 200
    assert tested.json()["blocked"] is False

    patched = await client.patch(
        f"/api/v1/automod/rules/{rule.json()['id']}",
        headers=alice,
        json={"rate_limit": 5, "rate_window_seconds": 30},
    )
    assert patched.status_code == 200
    assert patched.json()["rate_limit"] == 5
    assert patched.json()["rate_window_seconds"] == 30


async def test_automod_exempt_roles(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    role = await client.post(
        f"/api/v1/servers/{server_id}/roles",
        headers=alice,
        json={"name": "审核豁免", "color": 0x57F287},
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["id"]
    assigned = await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}",
        headers=alice,
        json={"assigned": True},
    )
    assert assigned.status_code == 200, assigned.text

    rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "豁免测试",
            "action": "block",
            "keywords": ["豁免词"],
            "exempt_role_ids": [role_id],
        },
    )
    assert rule.status_code == 201, rule.text
    assert rule.json()["exempt_role_ids"] == [role_id]

    exempt = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=bob,
        json={"content": "豁免词也不拦"},
    )
    assert exempt.status_code == 201, exempt.text

    other = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "不豁免", "action": "block", "keywords": ["普通词"]},
    )
    assert other.status_code == 201
    blocked = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=bob,
        json={"content": "普通词"},
    )
    assert blocked.status_code == 422

    invalid = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "错误角色",
            "action": "block",
            "keywords": ["x"],
            "exempt_role_ids": ["not-a-role"],
        },
    )
    assert invalid.status_code == 400


async def test_automod_exempt_channels(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    exempt_channel = world["channel"]["id"]
    other = await client.post(
        f"/api/v1/servers/{server_id}/channels",
        headers=alice,
        json={"name": "严格频道", "kind": "text"},
    )
    assert other.status_code == 201, other.text
    other_channel = other.json()["id"]

    rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "频道豁免",
            "action": "block",
            "keywords": ["频道词"],
            "exempt_channel_ids": [exempt_channel],
        },
    )
    assert rule.status_code == 201, rule.text
    assert rule.json()["exempt_channel_ids"] == [exempt_channel]

    allowed = await client.post(
        f"/api/v1/channels/{exempt_channel}/messages",
        headers=alice,
        json={"content": "频道词在豁免频道"},
    )
    assert allowed.status_code == 201, allowed.text

    blocked = await client.post(
        f"/api/v1/channels/{other_channel}/messages",
        headers=alice,
        json={"content": "频道词在严格频道"},
    )
    assert blocked.status_code == 422

    invalid = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "错误频道",
            "action": "block",
            "keywords": ["x"],
            "exempt_channel_ids": ["not-a-channel"],
        },
    )
    assert invalid.status_code == 400

    # 试跑没有频道上下文，不执行频道豁免
    tested = await client.post(
        f"/api/v1/servers/{server_id}/automod/test",
        headers=alice,
        json={"content": "频道词"},
    )
    assert tested.status_code == 200
    assert tested.json()["blocked"] is True

    patched = await client.patch(
        f"/api/v1/automod/rules/{rule.json()['id']}",
        headers=alice,
        json={"exempt_channel_ids": [exempt_channel, other_channel]},
    )
    assert patched.status_code == 200
    assert set(patched.json()["exempt_channel_ids"]) == {exempt_channel, other_channel}


async def test_automod_exempt_categories_and_import_export(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    category = await client.post(
        f"/api/v1/servers/{server_id}/categories",
        headers=alice,
        json={"name": "豁免分类"},
    )
    assert category.status_code == 201, category.text
    category_id = category.json()["id"]
    channel = await client.post(
        f"/api/v1/servers/{server_id}/channels",
        headers=alice,
        json={"name": "分类频道", "kind": "text", "category_id": category_id},
    )
    assert channel.status_code == 201, channel.text

    rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "分类豁免",
            "action": "block",
            "keywords": ["分类词"],
            "exempt_category_ids": [category_id],
        },
    )
    assert rule.status_code == 201, rule.text
    assert rule.json()["exempt_category_ids"] == [category_id]

    allowed = await client.post(
        f"/api/v1/channels/{channel.json()['id']}/messages",
        headers=alice,
        json={"content": "分类词"},
    )
    assert allowed.status_code == 201, allowed.text
    blocked = await client.post(
        f"/api/v1/channels/{world['channel']['id']}/messages",
        headers=alice,
        json={"content": "分类词"},
    )
    assert blocked.status_code == 422

    invalid = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "错误分类",
            "action": "block",
            "keywords": ["x"],
            "exempt_category_ids": ["not-a-category"],
        },
    )
    assert invalid.status_code == 400

    second_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "导入规则", "action": "warn", "keywords": ["导入词"]},
    )
    assert second_rule.status_code == 201

    exported = await client.get(
        f"/api/v1/servers/{server_id}/automod/export", headers=alice
    )
    assert exported.status_code == 200, exported.text
    payload = exported.json()
    assert payload["version"] == 1
    assert {item["name"] for item in payload["rules"]} >= {"分类豁免", "导入规则"}

    other = await create_server(client, alice, "导入目标服")
    imported = await client.post(
        f"/api/v1/servers/{other['id']}/automod/import",
        headers=alice,
        json={"rules": payload["rules"]},
    )
    assert imported.status_code == 200, imported.text
    assert imported.json()["created"] >= 2
    imported_rule = next(
        item for item in imported.json()["rules"] if item["name"] == "分类豁免"
    )
    # 跨服引用自动丢弃，关键词与触发条件保留
    assert imported_rule["exempt_category_ids"] == []
    assert imported_rule["keywords"] == ["分类词"]

    again = await client.post(
        f"/api/v1/servers/{other['id']}/automod/import",
        headers=alice,
        json={"rules": payload["rules"]},
    )
    assert again.status_code == 200
    assert again.json()["created"] == 0
    assert again.json()["skipped"] >= 2


async def test_automod_schedule_window(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    now = datetime.now(UTC)
    future = (now + timedelta(hours=1)).isoformat()
    past = (now - timedelta(hours=1)).isoformat()

    future_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "未来生效",
            "action": "block",
            "keywords": ["定时词"],
            "active_from": future,
        },
    )
    assert future_rule.status_code == 201, future_rule.text
    allowed = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "定时词"},
    )
    assert allowed.status_code == 201, allowed.text

    expired_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "已过期",
            "action": "block",
            "keywords": ["过期词"],
            "active_until": past,
        },
    )
    assert expired_rule.status_code == 201
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "过期词"},
        )
    ).status_code == 201

    active_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "当前生效",
            "action": "block",
            "keywords": ["生效词"],
            "active_from": past,
            "active_until": future,
        },
    )
    assert active_rule.status_code == 201, active_rule.text
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "生效词"},
        )
    ).status_code == 422

    invalid = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "错误时间", "action": "block", "keywords": ["x"], "active_from": "later"},
    )
    assert invalid.status_code == 400

    reversed_window = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "倒置时间",
            "action": "block",
            "keywords": ["x"],
            "active_from": future,
            "active_until": past,
        },
    )
    assert reversed_window.status_code == 400

    exported = await client.get(
        f"/api/v1/servers/{server_id}/automod/export", headers=alice
    )
    exported_rule = next(
        item for item in exported.json()["rules"] if item["name"] == "当前生效"
    )
    assert exported_rule["active_from"]
    assert exported_rule["active_until"]


async def test_automod_daily_window(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    now = datetime.now(UTC)

    def clock(value: datetime) -> str:
        return value.strftime("%H:%M")

    inside_from = clock(now - timedelta(minutes=5))
    inside_until = clock(now + timedelta(minutes=5))
    outside_from = clock(now + timedelta(minutes=120))
    outside_until = clock(now + timedelta(minutes=180))

    active = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "每日生效",
            "action": "block",
            "keywords": ["每日词"],
            "daily_from": inside_from,
            "daily_until": inside_until,
        },
    )
    assert active.status_code == 201, active.text
    assert active.json()["daily_from"] == inside_from
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "每日词"},
        )
    ).status_code == 422

    inactive = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "每日未生效",
            "action": "block",
            "keywords": ["夜间词"],
            "daily_from": outside_from,
            "daily_until": outside_until,
        },
    )
    assert inactive.status_code == 201, inactive.text
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "夜间词"},
        )
    ).status_code == 201

    missing = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "缺结束",
            "action": "block",
            "keywords": ["x"],
            "daily_from": "22:00",
        },
    )
    assert missing.status_code == 400

    equal = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "相同时间",
            "action": "block",
            "keywords": ["x"],
            "daily_from": "22:00",
            "daily_until": "22:00",
        },
    )
    assert equal.status_code == 400

    exported = await client.get(
        f"/api/v1/servers/{server_id}/automod/export", headers=alice
    )
    exported_rule = next(
        item for item in exported.json()["rules"] if item["name"] == "每日生效"
    )
    assert exported_rule["daily_from"] == inside_from
    assert exported_rule["daily_until"] == inside_until


async def test_automod_daily_weekdays(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    now = datetime.now(UTC)
    today = now.isoweekday()
    other_day = today % 7 + 1

    def clock(value: datetime) -> str:
        return value.strftime("%H:%M")

    window = {
        "daily_from": clock(now - timedelta(minutes=5)),
        "daily_until": clock(now + timedelta(minutes=5)),
    }

    today_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "今天生效",
            "action": "block",
            "keywords": ["星期词"],
            "daily_days": [today],
            **window,
        },
    )
    assert today_rule.status_code == 201, today_rule.text
    assert today_rule.json()["daily_days"] == [today]
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "星期词"},
        )
    ).status_code == 422

    other_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "其他天生效",
            "action": "block",
            "keywords": ["他日词"],
            "daily_days": [other_day],
            **window,
        },
    )
    assert other_rule.status_code == 201
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "他日词"},
        )
    ).status_code == 201

    invalid_day = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "错误星期",
            "action": "block",
            "keywords": ["x"],
            "daily_days": [8],
            **window,
        },
    )
    assert invalid_day.status_code == 400

    days_without_window = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "缺时段",
            "action": "block",
            "keywords": ["x"],
            "daily_days": [today],
        },
    )
    assert days_without_window.status_code == 400

    exported = await client.get(
        f"/api/v1/servers/{server_id}/automod/export", headers=alice
    )
    exported_rule = next(
        item for item in exported.json()["rules"] if item["name"] == "今天生效"
    )
    assert exported_rule["daily_days"] == [today]


async def test_automod_holiday_mode_and_oncall(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    from app.models import Notification

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    today = datetime.now(UTC).date().isoformat()
    now = datetime.now(UTC)
    outside = {
        "daily_from": (now + timedelta(hours=2)).strftime("%H:%M"),
        "daily_until": (now + timedelta(hours=3)).strftime("%H:%M"),
    }

    created = await client.post(
        f"/api/v1/servers/{server_id}/automod/holidays",
        headers=alice,
        json={"date": today, "name": "测试节日"},
    )
    assert created.status_code == 201, created.text
    holiday_id = created.json()["id"]
    duplicate = await client.post(
        f"/api/v1/servers/{server_id}/automod/holidays",
        headers=alice,
        json={"date": today},
    )
    assert duplicate.status_code == 409
    listed = await client.get(
        f"/api/v1/servers/{server_id}/automod/holidays", headers=alice
    )
    assert today in [row["date"] for row in listed.json()]

    active = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "节假日全天",
            "action": "block",
            "keywords": ["假日词"],
            "holiday_mode": "active",
            **outside,
        },
    )
    assert active.status_code == 201, active.text
    holiday_hit = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "假日词"},
    )
    assert holiday_hit.status_code == 422

    inactive = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={
            "name": "节假日停用",
            "action": "block",
            "keywords": ["停用词"],
            "holiday_mode": "inactive",
        },
    )
    assert inactive.status_code == 201
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "停用词"},
        )
    ).status_code == 201

    removed = await client.delete(
        f"/api/v1/automod/holidays/{holiday_id}", headers=alice
    )
    assert removed.status_code == 204
    # 节日删除后，active 规则回到每日时段，当前在时段外
    assert (
        await client.post(
            f"/api/v1/channels/{channel_id}/messages",
            headers=alice,
            json={"content": "假日词"},
        )
    ).status_code == 201

    oncall = await client.put(
        f"/api/v1/servers/{server_id}/oncall",
        headers=alice,
        json={"user_id": bob_id, "note": "22:00 后联系"},
    )
    assert oncall.status_code == 200, oncall.text
    assert oncall.json()["user_id"] == bob_id
    fetched = await client.get(f"/api/v1/servers/{server_id}/oncall", headers=alice)
    assert fetched.json()["note"] == "22:00 后联系"

    invalid = await client.put(
        f"/api/v1/servers/{server_id}/oncall",
        headers=alice,
        json={"user_id": "not-a-member"},
    )
    assert invalid.status_code == 400

    target = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "被举报消息"},
    )
    report = await client.post(
        "/api/v1/reports",
        headers=alice,
        json={
            "target_kind": "message",
            "target_id": target.json()["id"],
            "reason": "spam",
            "detail": "值班测试",
        },
    )
    assert report.status_code == 201, report.text
    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == bob_id,
                    Notification.kind == "report_oncall",
                )
            )
        ).all()
        assert rows


async def test_oncall_shift_rotation(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    from app.models import Notification

    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)
    starts = (now - timedelta(hours=1)).isoformat()
    ends = (now + timedelta(hours=1)).isoformat()

    created = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": starts,
            "ends_at": ends,
            "note": "夜间轮班",
        },
    )
    assert created.status_code == 201, created.text
    shift_id = created.json()["id"]

    current = await client.get(f"/api/v1/servers/{server_id}/oncall", headers=alice)
    assert current.status_code == 200, current.text
    assert current.json()["user_id"] == bob_id
    assert current.json()["source"] == "shift"
    assert current.json()["note"] == "夜间轮班"

    overlap = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(minutes=30)).isoformat(),
            "ends_at": (now + timedelta(minutes=30)).isoformat(),
        },
    )
    assert overlap.status_code == 400

    reversed_window = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now + timedelta(hours=3)).isoformat(),
            "ends_at": (now + timedelta(hours=2)).isoformat(),
        },
    )
    assert reversed_window.status_code == 400

    invalid_user = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": "not-a-member",
            "starts_at": (now + timedelta(hours=4)).isoformat(),
            "ends_at": (now + timedelta(hours=5)).isoformat(),
        },
    )
    assert invalid_user.status_code == 400

    listed = await client.get(
        f"/api/v1/servers/{server_id}/oncall/shifts", headers=alice
    )
    assert shift_id in [row["id"] for row in listed.json()]

    far = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now + timedelta(days=40)).isoformat(),
            "ends_at": (now + timedelta(days=41)).isoformat(),
        },
    )
    assert far.status_code == 201, far.text
    windowed = await client.get(
        f"/api/v1/servers/{server_id}/oncall/shifts?days=30", headers=alice
    )
    assert windowed.status_code == 200
    windowed_ids = [row["id"] for row in windowed.json()]
    assert shift_id in windowed_ids
    assert far.json()["id"] not in windowed_ids
    current_row = next(row for row in windowed.json() if row["id"] == shift_id)
    assert current_row["active"] is True

    calendar = await client.get(
        f"/api/v1/servers/{server_id}/oncall/calendar?days=30", headers=alice
    )
    assert calendar.status_code == 200, calendar.text
    data = calendar.json()
    assert data["days"] == 30
    assert len(data["items"]) == 30
    assert data["items"][0]["date"] == now.date().isoformat()
    assert data["items"][0]["weekday"] == now.isoweekday()
    assert shift_id in [row["id"] for row in data["items"][0]["shifts"]]

    week = await client.get(
        f"/api/v1/servers/{server_id}/oncall/calendar?days=7", headers=alice
    )
    assert len(week.json()["items"]) == 7
    bad_range = await client.get(
        f"/api/v1/servers/{server_id}/oncall/calendar?days=5", headers=alice
    )
    assert bad_range.status_code == 422

    # 设置兜底值班人后删除轮班，应回落到兜底
    fallback = await client.put(
        f"/api/v1/servers/{server_id}/oncall",
        headers=alice,
        json={"user_id": bob_id, "note": "兜底"},
    )
    assert fallback.status_code == 200
    removed = await client.delete(
        f"/api/v1/servers/oncall/shifts/{shift_id}", headers=alice
    )
    assert removed.status_code == 204
    after = await client.get(f"/api/v1/servers/{server_id}/oncall", headers=alice)
    assert after.json()["source"] == "fallback"

    # 新建轮班后举报应通知轮班人
    created_again = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(minutes=5)).isoformat(),
            "ends_at": (now + timedelta(minutes=30)).isoformat(),
            "note": "临时值班",
        },
    )
    assert created_again.status_code == 201
    target = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "轮班举报"},
    )
    report = await client.post(
        "/api/v1/reports",
        headers=alice,
        json={
            "target_kind": "message",
            "target_id": target.json()["id"],
            "reason": "spam",
        },
    )
    assert report.status_code == 201, report.text
    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == bob_id,
                    Notification.kind == "report_oncall",
                )
            )
        ).all()
        assert rows


async def test_oncall_handoff_notifications(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    from app.models import Notification
    from app.services import oncall_handoff

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    alice_id = world["alice_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)

    current = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(hours=1)).isoformat(),
            "ends_at": (now + timedelta(hours=1)).isoformat(),
            "note": "当前班",
        },
    )
    assert current.status_code == 201, current.text

    assert await oncall_handoff.run_once() >= 1
    async with SessionLocal() as db:
        starts = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == bob_id,
                    Notification.kind == "oncall_handoff",
                    Notification.title == "值班开始",
                )
            )
        ).all()
        assert starts
    assert await oncall_handoff.run_once() == 0

    past = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": world["alice_user"]["id"],
            "starts_at": (now - timedelta(hours=4)).isoformat(),
            "ends_at": (now - timedelta(hours=2)).isoformat(),
            "note": "上一班",
        },
    )
    assert past.status_code == 201, past.text

    sent = await oncall_handoff.run_once()
    assert sent >= 2
    async with SessionLocal() as db:
        ended = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == alice_id,
                    Notification.kind == "oncall_handoff",
                    Notification.title == "值班结束",
                )
            )
        ).all()
        assert ended
        handoff = (
            await db.scalars(
                select(Notification).where(
                    Notification.user_id == bob_id,
                    Notification.kind == "oncall_handoff",
                    Notification.title == "值班交接",
                )
            )
        ).all()
        assert handoff
    assert await oncall_handoff.run_once() == 0


async def test_oncall_export_and_ical_feed(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)
    shift = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(minutes=10)).isoformat(),
            "ends_at": (now + timedelta(minutes=50)).isoformat(),
            "note": "日历导出",
        },
    )
    assert shift.status_code == 201, shift.text

    exported = await client.get(
        f"/api/v1/servers/{server_id}/oncall/export?days=30", headers=alice
    )
    assert exported.status_code == 200, exported.text
    data = exported.json()
    assert data["version"] == 1
    assert shift.json()["id"] in [row["id"] for row in data["items"]]

    csv_export = await client.get(
        f"/api/v1/servers/{server_id}/oncall/export.csv?days=30", headers=alice
    )
    assert csv_export.status_code == 200, csv_export.text
    assert csv_export.headers["content-type"].startswith("text/csv")
    assert "date,start,end,user,note" in csv_export.text
    assert "日历导出" in csv_export.text
    assert "attachment" in csv_export.headers["content-disposition"]

    token_response = await client.post(
        f"/api/v1/servers/{server_id}/oncall/feed-token", headers=alice
    )
    assert token_response.status_code == 200, token_response.text
    token = token_response.json()["token"]
    assert token_response.json()["url"].endswith(".ics")

    feed = await client.get(f"/api/v1/oncall/{token}.ics")
    assert feed.status_code == 200, feed.text
    assert "BEGIN:VCALENDAR" in feed.text
    assert "SUMMARY:值班" in feed.text
    assert "DESCRIPTION:日历导出" in feed.text
    assert "BEGIN:VEVENT" in feed.text

    rotated = await client.post(
        f"/api/v1/servers/{server_id}/oncall/feed-token", headers=alice
    )
    assert rotated.status_code == 200
    old_feed = await client.get(f"/api/v1/oncall/{token}.ics")
    assert old_feed.status_code == 404
    new_token = rotated.json()["token"]
    assert (await client.get(f"/api/v1/oncall/{new_token}.ics")).status_code == 200

    revoked = await client.delete(
        f"/api/v1/servers/{server_id}/oncall/feed-token", headers=alice
    )
    assert revoked.status_code == 204
    assert (await client.get(f"/api/v1/oncall/{new_token}.ics")).status_code == 404
    assert (
        await client.get("/api/v1/oncall/not-a-token.ics")
    ).status_code == 404


async def test_oncall_history_pagination(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)

    for index in range(2):
        created = await client.post(
            f"/api/v1/servers/{server_id}/oncall/shifts",
            headers=alice,
            json={
                "user_id": bob_id,
                "starts_at": (now - timedelta(hours=6 - index)).isoformat(),
                "ends_at": (now - timedelta(hours=5 - index)).isoformat(),
                "note": f"历史 {index}",
            },
        )
        assert created.status_code == 201, created.text

    alice_shift = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": world["alice_user"]["id"],
            "starts_at": (now - timedelta(hours=10)).isoformat(),
            "ends_at": (now - timedelta(hours=9)).isoformat(),
            "note": "Alice 历史",
        },
    )
    assert alice_shift.status_code == 201, alice_shift.text

    current = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(minutes=5)).isoformat(),
            "ends_at": (now + timedelta(minutes=30)).isoformat(),
        },
    )
    assert current.status_code == 201

    first = await client.get(
        f"/api/v1/servers/{server_id}/oncall/history?limit=1&offset=0",
        headers=alice,
    )
    assert first.status_code == 200, first.text
    data = first.json()
    assert len(data["items"]) == 1
    assert data["items"][0]["note"] == "历史 1"
    assert data["has_more"] is True
    assert data["next_offset"] == 1

    second = await client.get(
        f"/api/v1/servers/{server_id}/oncall/history?limit=1&offset=1",
        headers=alice,
    )
    assert second.status_code == 200
    assert second.json()["items"][0]["note"] == "历史 0"
    assert second.json()["has_more"] is True

    all_rows = await client.get(
        f"/api/v1/servers/{server_id}/oncall/history?limit=20", headers=alice
    )
    assert any(row["note"] == "Alice 历史" for row in all_rows.json()["items"])

    filtered = await client.get(
        f"/api/v1/servers/{server_id}/oncall/history?limit=20&user_id={bob_id}",
        headers=alice,
    )
    assert filtered.status_code == 200
    assert all(row["user_id"] == bob_id for row in filtered.json()["items"])
    assert any(row["note"] == "历史 0" for row in filtered.json()["items"])

    empty = await client.get(
        f"/api/v1/servers/{server_id}/oncall/history?user_id=not-a-member",
        headers=alice,
    )
    assert empty.status_code == 200
    assert empty.json()["items"] == []


async def test_oncall_hours_stats(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    alice_id = world["alice_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)

    past = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": alice_id,
            "starts_at": (now - timedelta(hours=3)).isoformat(),
            "ends_at": (now - timedelta(hours=2)).isoformat(),
        },
    )
    assert past.status_code == 201, past.text
    current = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (now - timedelta(minutes=30)).isoformat(),
            "ends_at": (now + timedelta(minutes=30)).isoformat(),
        },
    )
    assert current.status_code == 201, current.text

    stats = await client.get(
        f"/api/v1/servers/{server_id}/oncall/stats?days=30", headers=alice
    )
    assert stats.status_code == 200, stats.text
    data = stats.json()
    assert data["days"] == 30
    assert data["current_user_id"] == bob_id
    by_user = {item["user_id"]: item for item in data["items"]}
    assert 59 <= by_user[alice_id]["minutes"] <= 61
    assert 29 <= by_user[bob_id]["minutes"] <= 31
    assert by_user[bob_id]["current"] is True
    assert by_user[bob_id]["shift_count"] == 1
    assert data["items"][0]["user_id"] == alice_id
    assert data["total_minutes"] >= 89

    week = await client.get(
        f"/api/v1/servers/{server_id}/oncall/stats?days=7", headers=alice
    )
    assert week.status_code == 200
    assert week.json()["days"] == 7
    bad = await client.get(
        f"/api/v1/servers/{server_id}/oncall/stats?days=0", headers=alice
    )
    assert bad.status_code == 422


async def test_oncall_minutes_trend(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, time, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)
    midnight = datetime.combine(now.date(), time.min).replace(tzinfo=UTC)

    cross_day = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": (midnight - timedelta(minutes=30)).isoformat(),
            "ends_at": (midnight + timedelta(minutes=30)).isoformat(),
        },
    )
    assert cross_day.status_code == 201, cross_day.text

    trend = await client.get(
        f"/api/v1/servers/{server_id}/oncall/trend?days=7", headers=alice
    )
    assert trend.status_code == 200, trend.text
    data = trend.json()
    assert data["days"] == 7
    assert len(data["items"]) == 7
    assert data["items"][-1]["date"] == now.date().isoformat()
    assert data["items"][-2]["date"] == (now.date() - timedelta(days=1)).isoformat()
    assert data["items"][-2]["minutes"] == 30
    assert 0 <= data["items"][-1]["minutes"] <= 30
    assert data["total_minutes"] >= 30
    assert data["items"][-2]["shift_count"] == 1

    month = await client.get(
        f"/api/v1/servers/{server_id}/oncall/trend?days=30", headers=alice
    )
    assert len(month.json()["items"]) == 30
    bad = await client.get(
        f"/api/v1/servers/{server_id}/oncall/trend?days=0", headers=alice
    )
    assert bad.status_code == 422


async def test_oncall_load_health(client: AsyncClient, world: dict) -> None:
    from datetime import UTC, datetime, timedelta

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    alice_id = world["alice_user"]["id"]
    await _add_member(world, bob_id)
    now = datetime.now(UTC)

    empty = await client.get(
        f"/api/v1/servers/{server_id}/oncall/health?days=7", headers=alice
    )
    assert empty.status_code == 200, empty.text
    data = empty.json()
    assert data["coverage_percent"] == 0.0
    assert data["uncovered_minutes"] > 0
    assert any(item["kind"] == "gap" for item in data["warnings"])

    await client.put(
        f"/api/v1/servers/{server_id}/oncall",
        headers=alice,
        json={"user_id": bob_id, "note": "兜底覆盖"},
    )
    covered = await client.get(
        f"/api/v1/servers/{server_id}/oncall/health?days=7", headers=alice
    )
    assert covered.json()["coverage_percent"] == 100.0
    assert covered.json()["uncovered_minutes"] == 0
    assert not any(item["kind"] == "gap" for item in covered.json()["warnings"])

    await client.put(
        f"/api/v1/servers/{server_id}/oncall",
        headers=alice,
        json={"user_id": None},
    )
    long_shift = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": bob_id,
            "starts_at": now.isoformat(),
            "ends_at": (now + timedelta(hours=20)).isoformat(),
        },
    )
    assert long_shift.status_code == 201, long_shift.text
    short_shift = await client.post(
        f"/api/v1/servers/{server_id}/oncall/shifts",
        headers=alice,
        json={
            "user_id": alice_id,
            "starts_at": (now + timedelta(hours=21)).isoformat(),
            "ends_at": (now + timedelta(hours=22)).isoformat(),
        },
    )
    assert short_shift.status_code == 201, short_shift.text

    loaded = await client.get(
        f"/api/v1/servers/{server_id}/oncall/health?days=7", headers=alice
    )
    assert loaded.status_code == 200
    kinds = {item["kind"] for item in loaded.json()["warnings"]}
    assert "long_shift" in kinds
    assert "overload" in kinds
    assert 0 < loaded.json()["coverage_percent"] < 100


async def test_automod_permissions_and_audit_log(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    denied_rule = await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=bob,
        json={"name": "越权", "action": "block", "keywords": ["x"]},
    )
    assert denied_rule.status_code == 403

    await client.post(
        f"/api/v1/servers/{server_id}/automod/rules",
        headers=alice,
        json={"name": "规则", "action": "warn", "keywords": ["提示"]},
    )

    logs = (await client.get(f"/api/v1/servers/{server_id}/audit", headers=alice)).json()
    assert logs["items"] and all("created_at" in item for item in logs["items"])
    assert all(item["minutes_ago"] >= 0 for item in logs["items"])

    filtered = (await client.get(f"/api/v1/servers/{server_id}/audit?kind=server", headers=alice)).json()
    assert all(item["kind"] == "server" for item in filtered["items"])

    oldest = logs["items"][-1]["id"]
    older = (
        await client.get(
            f"/api/v1/servers/{server_id}/audit?before={oldest}", headers=alice
        )
    ).json()
    assert older["items"] == [] and older["has_more"] is False

    assert (await client.get(f"/api/v1/servers/{server_id}/audit", headers=bob)).status_code == 403
    assert (await client.delete(f"/api/v1/servers/{server_id}/audit", headers=bob)).status_code == 403

    pruned = await client.delete(
        f"/api/v1/servers/{server_id}/audit?older_than_days=30", headers=alice
    )
    assert pruned.status_code == 200 and pruned.json()["deleted"] == 0
    after_prune = (await client.get(f"/api/v1/servers/{server_id}/audit", headers=alice)).json()
    assert any("清理了 30 天前" in item["detail"] for item in after_prune["items"])

    cleared = await client.delete(f"/api/v1/servers/{server_id}/audit", headers=alice)
    assert cleared.status_code == 200
    assert (await client.get(f"/api/v1/servers/{server_id}/audit", headers=alice)).json()["items"] == []
