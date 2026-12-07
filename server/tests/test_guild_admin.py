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
        if everyone is not None:
            existing = await db.get(MemberRole, (server_id, user_id, everyone.id))
            if existing is None:
                db.add(MemberRole(server_id=server_id, user_id=user_id, role_id=everyone.id))
        await db.commit()


async def test_members_nickname_and_kick(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    members = (await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)).json()
    assert {m["user_id"] for m in members} == {world["alice_user"]["id"], bob_id}
    assert next(m for m in members if m["user_id"] == world["alice_user"]["id"])["is_owner"] is True

    # 本人可改自己的昵称，改他人需要 MANAGE_SERVER
    own = await client.patch(
        f"/api/v1/servers/{server_id}/members/{bob_id}", headers=bob, json={"nickname": "小鲍"}
    )
    assert own.status_code == 200 and own.json()["nickname"] == "小鲍"
    forbidden = await client.patch(
        f"/api/v1/servers/{server_id}/members/{world['alice_user']['id']}", headers=bob, json={"nickname": "x"}
    )
    assert forbidden.status_code == 403

    # 清空昵称回退显示名
    cleared = await client.patch(
        f"/api/v1/servers/{server_id}/members/{bob_id}", headers=alice, json={"nickname": ""}
    )
    assert cleared.json()["nickname"] == ""

    kicked = await client.delete(f"/api/v1/servers/{server_id}/members/{bob_id}", headers=alice)
    assert kicked.status_code == 200
    assert (await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)).json().__len__() == 1

    # 目标已不是成员
    again = await client.delete(f"/api/v1/servers/{server_id}/members/{bob_id}", headers=alice)
    assert again.status_code == 404


async def test_roles_hierarchy_and_matrix(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    created = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "版主", "color": 0x00FF00}
    )
    assert created.status_code == 201, created.text
    role_id = created.json()["id"]

    denied = await client.post(f"/api/v1/servers/{server_id}/roles", headers=bob, json={"name": "越权"})
    assert denied.status_code == 403

    assigned = await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}", headers=alice, json={"assigned": True}
    )
    assert assigned.status_code == 200
    assert role_id in assigned.json()["role_ids"]

    matrix = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={"items": [{"role_id": role_id, "permission": "MANAGE_ROLES", "state": "allow"}]},
    )
    assert matrix.status_code == 200
    read = (await client.get(f"/api/v1/servers/{server_id}/permissions", headers=alice)).json()
    assert {"role_id": role_id, "permission": "MANAGE_ROLES", "state": "allow"} in read["items"]

    changes = await client.get(
        f"/api/v1/servers/{server_id}/permissions/changes", headers=alice
    )
    assert changes.status_code == 200, changes.text
    entry = changes.json()["items"][0]
    assert entry["scope"] == "server"
    assert entry["actor_name"]
    assert entry["changes"] == [
        {
            "role_id": role_id,
            "permission": "MANAGE_ROLES",
            "before": "inherit",
            "after": "allow",
        }
    ]
    csv = await client.get(
        f"/api/v1/servers/{server_id}/permissions/changes.csv", headers=alice
    )
    assert csv.status_code == 200, csv.text
    assert "created_at,actor,scope,channel,role_id,permission,before,after" in csv.text
    assert "MANAGE_ROLES" in csv.text and "inherit" in csv.text and "allow" in csv.text

    bad_permission = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={"items": [{"role_id": role_id, "permission": "FLY", "state": "allow"}]},
    )
    assert bad_permission.status_code == 400

    # 低角色不能改高角色
    high = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "高层", "position": 50}
    )
    high_id = high.json()["id"]
    patch_high = await client.patch(f"/api/v1/roles/{high_id}", headers=bob, json={"name": "改名"})
    assert patch_high.status_code == 403

    everyone = next(
        r for r in (await client.get(f"/api/v1/servers/{server_id}/roles", headers=alice)).json()
        if r["is_everyone"]
    )
    delete_everyone = await client.delete(f"/api/v1/roles/{everyone['id']}", headers=alice)
    assert delete_everyone.status_code == 409

    deleted = await client.delete(f"/api/v1/roles/{role_id}", headers=alice)
    assert deleted.status_code == 200
    current_roles = (await client.get(f"/api/v1/servers/{server_id}/roles", headers=alice)).json()
    assert all(r["id"] != role_id for r in current_roles)


async def test_channel_override_hides_channel(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    await _add_member(world, world["bob_user"]["id"])

    async with SessionLocal() as db:
        everyone = await db.scalar(select(Role).where(Role.server_id == server_id, Role.is_everyone.is_(True)))
        assert everyone is not None
        everyone_id = everyone.id

    written = await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={"items": [{"role_id": everyone_id, "permission": "VIEW_CHANNEL", "state": "deny"}]},
    )
    assert written.status_code == 200, written.text

    assert (await client.get(f"/api/v1/channels/{channel_id}/messages", headers=bob)).status_code == 404
    assert (await client.get(f"/api/v1/channels/{channel_id}/messages", headers=alice)).status_code == 200

    overrides = (await client.get(f"/api/v1/channels/{channel_id}/overrides", headers=alice)).json()
    assert {"role_id": everyone_id, "permission": "VIEW_CHANNEL", "state": "deny"} in overrides["items"]

    # 继承覆盖后恢复
    restored = await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={"items": [{"role_id": everyone_id, "permission": "VIEW_CHANNEL", "state": "inherit"}]},
    )
    assert restored.status_code == 200
    assert (await client.get(f"/api/v1/channels/{channel_id}/messages", headers=bob)).status_code == 200


async def test_ban_blocks_invite_and_unban(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    banned = await client.post(
        f"/api/v1/servers/{server_id}/bans",
        headers=alice,
        json={"user_id": bob_id, "reason": "spam", "delete_days": 0},
    )
    assert banned.status_code == 201, banned.text
    assert banned.json()["user_id"] == bob_id

    listed = (await client.get(f"/api/v1/servers/{server_id}/bans", headers=alice)).json()
    assert [b["user_id"] for b in listed] == [bob_id]
    assert (await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)).json().__len__() == 1

    # 封禁后不能通过邀请加入
    invite = await client.post(f"/api/v1/channels/{world['channel']['id']}/invites", headers=alice, json={})
    accept = await client.post(f"/api/v1/invites/{invite.json()['code']}/accept", headers=bob)
    assert accept.status_code == 403

    unbanned = await client.delete(f"/api/v1/servers/{server_id}/bans/{bob_id}", headers=alice)
    assert unbanned.status_code == 200
    rejoin = await client.post(f"/api/v1/invites/{invite.json()['code']}/accept", headers=bob)
    assert rejoin.status_code == 200

    no_perm = await client.get(f"/api/v1/servers/{server_id}/bans", headers=bob)
    assert no_perm.status_code == 403


async def test_owner_cannot_be_banned_or_kicked(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)

    # bob 无 KICK/BAN 权限
    kick = await client.delete(
        f"/api/v1/servers/{server_id}/members/{world['alice_user']['id']}", headers=bob
    )
    assert kick.status_code == 403

    # owner 不能封自己（先给 bob 一个高角色也没用）
    ban = await client.post(
        f"/api/v1/servers/{server_id}/bans",
        headers=alice,
        json={"user_id": world["alice_user"]["id"], "reason": "x", "delete_days": 0},
    )
    assert ban.status_code == 403


async def test_second_server_is_isolated(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    other = await create_server(client, alice, "另一个世界")
    assert other["id"] != world["server"]["id"]
    members = (await client.get(f"/api/v1/servers/{other['id']}/members", headers=alice)).json()
    assert len(members) == 1


async def test_role_hierarchy_reorder(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    first = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "角色甲"}
    )
    second = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "角色乙"}
    )
    first_id = first.json()["id"]
    second_id = second.json()["id"]

    reordered = await client.put(
        f"/api/v1/servers/{server_id}/roles/order",
        headers=alice,
        json={"role_ids": [first_id, second_id]},
    )
    assert reordered.status_code == 200, reordered.text
    names = [role["name"] for role in reordered.json()]
    assert names == ["角色甲", "角色乙"]
    assert [role["position"] for role in reordered.json()] == [2, 1]

    listed = await client.get(f"/api/v1/servers/{server_id}/roles", headers=alice)
    assert [role["name"] for role in listed.json()] == ["角色甲", "角色乙", "@everyone"]
    everyone = next(role for role in listed.json() if role["is_everyone"])
    assert everyone["position"] == 0

    duplicate = await client.put(
        f"/api/v1/servers/{server_id}/roles/order",
        headers=alice,
        json={"role_ids": [first_id, first_id]},
    )
    assert duplicate.status_code == 400

    missing = await client.put(
        f"/api/v1/servers/{server_id}/roles/order",
        headers=alice,
        json={"role_ids": [first_id]},
    )
    assert missing.status_code == 400


async def test_role_icons(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    created = await client.post(
        f"/api/v1/servers/{server_id}/roles",
        headers=alice,
        json={"name": "图标角色", "icon": "  🛠  "},
    )
    assert created.status_code == 201, created.text
    assert created.json()["icon"] == "🛠"
    role_id = created.json()["id"]

    patched = await client.patch(
        f"/api/v1/roles/{role_id}", headers=alice, json={"icon": "MOD"}
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["icon"] == "MOD"

    listed = await client.get(f"/api/v1/servers/{server_id}/roles", headers=alice)
    assert next(role for role in listed.json() if role["id"] == role_id)["icon"] == "MOD"

    cleared = await client.patch(
        f"/api/v1/roles/{role_id}", headers=alice, json={"icon": "   "}
    )
    assert cleared.status_code == 200
    assert cleared.json()["icon"] == ""

    too_long = await client.patch(
        f"/api/v1/roles/{role_id}", headers=alice, json={"icon": "x" * 33}
    )
    assert too_long.status_code == 422


async def test_channel_permission_overrides(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "频道权限角色"}
    )
    role_id = role.json()["id"]

    written = await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "deny"},
                {"role_id": role_id, "permission": "VIEW_CHANNEL", "state": "allow"},
            ]
        },
    )
    assert written.status_code == 200, written.text
    loaded = await client.get(f"/api/v1/channels/{channel_id}/overrides", headers=alice)
    assert loaded.status_code == 200
    states = {
        (item["role_id"], item["permission"]): item["state"]
        for item in loaded.json()["items"]
    }
    assert states[(role_id, "SEND_MESSAGES")] == "deny"
    assert states[(role_id, "VIEW_CHANNEL")] == "allow"

    cleared = await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "inherit"}
            ]
        },
    )
    assert cleared.status_code == 200
    after = await client.get(f"/api/v1/channels/{channel_id}/overrides", headers=alice)
    assert (role_id, "SEND_MESSAGES") not in {
        (item["role_id"], item["permission"]) for item in after.json()["items"]
    }

    invalid = await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "NOT_A_PERMISSION", "state": "allow"}
            ]
        },
    )
    assert invalid.status_code == 400


async def test_member_channel_permission_check(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "限制发言"}
    )
    role_id = role.json()["id"]
    await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}",
        headers=alice,
        json={"assigned": True},
    )
    await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "deny"}
            ]
        },
    )

    checked = await client.get(
        f"/api/v1/channels/{channel_id}/members/{bob_id}/permissions",
        headers=alice,
    )
    assert checked.status_code == 200, checked.text
    data = checked.json()
    assert data["user_id"] == bob_id
    assert "VIEW_CHANNEL" in data["permissions"]
    assert "SEND_MESSAGES" not in data["permissions"]
    assert [role["name"] for role in data["roles"]].count("限制发言") == 1

    denied = await client.get(
        f"/api/v1/channels/{channel_id}/members/{bob_id}/permissions", headers=bob
    )
    assert denied.status_code == 403


async def test_channel_override_preview(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    channel_id = world["channel"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "预览角色"}
    )
    role_id = role.json()["id"]
    await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}",
        headers=alice,
        json={"assigned": True},
    )
    await client.put(
        f"/api/v1/channels/{channel_id}/overrides",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "deny"}
            ]
        },
    )

    preview = await client.post(
        f"/api/v1/channels/{channel_id}/overrides/preview",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "inherit"},
                {"role_id": role_id, "permission": "VIEW_CHANNEL", "state": "deny"},
            ]
        },
    )
    assert preview.status_code == 200, preview.text
    items = {item["user_id"]: item for item in preview.json()["items"]}
    assert bob_id in items
    changes = {item["permission"]: (item["before"], item["after"]) for item in items[bob_id]["changes"]}
    assert changes["SEND_MESSAGES"] == (False, True)
    assert changes["VIEW_CHANNEL"] == (True, False)


async def test_batch_channel_overrides(client: AsyncClient, world: dict) -> None:
    from tests.conftest import create_channel

    alice = world["alice"]
    server_id = world["server"]["id"]
    first = world["channel"]["id"]
    second = await create_channel(client, alice, server_id, "批量目标")
    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "批量角色"}
    )
    role_id = role.json()["id"]

    result = await client.post(
        f"/api/v1/servers/{server_id}/overrides/batch",
        headers=alice,
        json={
            "channel_ids": [first, second["id"]],
            "items": [
                {"role_id": role_id, "permission": "SEND_MESSAGES", "state": "deny"},
                {"role_id": role_id, "permission": "VIEW_CHANNEL", "state": "allow"},
            ],
        },
    )
    assert result.status_code == 200, result.text
    assert result.json()["channels"] == 2
    for channel_id in (first, second["id"]):
        loaded = await client.get(
            f"/api/v1/channels/{channel_id}/overrides", headers=alice
        )
        states = {
            (item["role_id"], item["permission"]): item["state"]
            for item in loaded.json()["items"]
        }
        assert states[(role_id, "SEND_MESSAGES")] == "deny"
        assert states[(role_id, "VIEW_CHANNEL")] == "allow"


async def test_bulk_assign_role(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "批量角色"}
    )
    role_id = role.json()["id"]

    assigned = await client.put(
        f"/api/v1/servers/{server_id}/roles/{role_id}/members",
        headers=alice,
        json={"user_ids": [bob_id], "assigned": True},
    )
    assert assigned.status_code == 200, assigned.text
    assert assigned.json()["updated"] == 1
    members = (await client.get(f"/api/v1/servers/{server_id}/members", headers=alice)).json()
    bob = next(item for item in members if item["user_id"] == bob_id)
    assert role_id in bob["role_ids"]

    removed = await client.put(
        f"/api/v1/servers/{server_id}/roles/{role_id}/members",
        headers=alice,
        json={"user_ids": [bob_id], "assigned": False},
    )
    assert removed.status_code == 200
    assert removed.json()["updated"] == 1

    invalid = await client.put(
        f"/api/v1/servers/{server_id}/roles/{role_id}/members",
        headers=alice,
        json={"user_ids": ["not-a-member"], "assigned": True},
    )
    assert invalid.status_code == 400


async def test_discover_join_respects_ban(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await _add_member(world, bob_id)
    banned = await client.post(
        f"/api/v1/servers/{server_id}/bans",
        headers=alice,
        json={"user_id": bob_id, "reason": "测试封禁"},
    )
    assert banned.status_code == 201, banned.text
    join = await client.post(f"/api/v1/discover/servers/{server_id}/join", headers=bob)
    assert join.status_code == 403
    assert "封禁" in join.json()["error"]["message"]


async def test_permission_template_export_import(client: AsyncClient) -> None:
    from tests.conftest import auth_headers, create_channel, create_server

    owner = await auth_headers(client, "template-owner@example.com")
    source = await create_server(client, owner, "模板源服")
    source_channel = await create_channel(
        client, owner, source["id"], "模板频道", "text"
    )
    role = await client.post(
        f"/api/v1/servers/{source['id']}/roles",
        headers=owner,
        json={"name": "审核员", "color": 0x57F287},
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["id"]
    await client.put(
        f"/api/v1/servers/{source['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {"role_id": role_id, "permission": "BAN_MEMBERS", "state": "allow"}
            ]
        },
    )
    await client.put(
        f"/api/v1/channels/{source_channel['id']}/overrides",
        headers=owner,
        json={
            "items": [
                {"role_id": role_id, "permission": "VIEW_CHANNEL", "state": "deny"}
            ]
        },
    )
    exported = await client.get(
        f"/api/v1/servers/{source['id']}/permission-template", headers=owner
    )
    assert exported.status_code == 200, exported.text
    template = exported.json()
    assert any(item["name"] == "审核员" for item in template["roles"])
    assert any(
        item["role_name"] == "审核员"
        and item["permission"] == "VIEW_CHANNEL"
        and item["state"] == "deny"
        for item in template["channel_overrides"]
    )

    target = await create_server(client, owner, "模板目标服")
    await create_channel(client, owner, target["id"], "模板频道", "text")
    imported = await client.post(
        f"/api/v1/servers/{target['id']}/permission-template",
        headers=owner,
        json=template,
    )
    assert imported.status_code == 200, imported.text
    assert imported.json()["created_roles"] >= 1

    roles = (await client.get(f"/api/v1/servers/{target['id']}/roles", headers=owner)).json()
    imported_role = next(item for item in roles if item["name"] == "审核员")
    matrix = (
        await client.get(f"/api/v1/servers/{target['id']}/permissions", headers=owner)
    ).json()
    assert {
        "role_id": imported_role["id"],
        "permission": "BAN_MEMBERS",
        "state": "allow",
    } in matrix["items"]

    target_channel = next(
        item
        for item in (
            await client.get(f"/api/v1/servers/{target['id']}/channels", headers=owner)
        ).json()["channels"]
        if item["name"] == "模板频道"
    )
    overrides = (
        await client.get(f"/api/v1/channels/{target_channel['id']}/overrides", headers=owner)
    ).json()
    assert any(
        item["role_id"] == imported_role["id"]
        and item["permission"] == "VIEW_CHANNEL"
        and item["state"] == "deny"
        for item in overrides["items"]
    )

    changes = (
        await client.get(f"/api/v1/servers/{target['id']}/permissions/changes", headers=owner)
    ).json()
    assert changes["items"]

    again = await client.post(
        f"/api/v1/servers/{target['id']}/permission-template",
        headers=owner,
        json=template,
    )
    assert again.status_code == 200
    assert again.json()["created_roles"] == 0
    roles_after = (await client.get(f"/api/v1/servers/{target['id']}/roles", headers=owner)).json()
    assert len([item for item in roles_after if item["name"] == "审核员"]) == 1


async def test_permission_template_versions(client: AsyncClient) -> None:
    from tests.conftest import auth_headers, create_server

    owner = await auth_headers(client, "template-version@example.com")
    server = await create_server(client, owner, "模板版本服")
    role = await client.post(
        f"/api/v1/servers/{server['id']}/roles",
        headers=owner,
        json={"name": "版主", "color": 0x5865F2},
    )
    role_id = role.json()["id"]
    await client.put(
        f"/api/v1/servers/{server['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {"role_id": role_id, "permission": "KICK_MEMBERS", "state": "allow"}
            ]
        },
    )
    first = await client.post(
        f"/api/v1/servers/{server['id']}/permission-templates",
        headers=owner,
        json={"name": "标准版"},
    )
    assert first.status_code == 201, first.text
    assert first.json()["version"] == 1

    await client.put(
        f"/api/v1/servers/{server['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {"role_id": role_id, "permission": "KICK_MEMBERS", "state": "deny"}
            ]
        },
    )
    second = await client.post(
        f"/api/v1/servers/{server['id']}/permission-templates",
        headers=owner,
        json={"name": "标准版"},
    )
    assert second.status_code == 201
    assert second.json()["version"] == 2

    diff = await client.get(
        f"/api/v1/permission-templates/{first.json()['id']}/diff", headers=owner
    )
    assert diff.status_code == 200, diff.text
    assert diff.json()["template_name"] == "标准版"
    assert any(
        item["role_name"] == "版主"
        and item["permission"] == "KICK_MEMBERS"
        and item["before"] == "allow"
        and item["after"] == "deny"
        for item in diff.json()["permission_changes"]
    )

    listed = await client.get(
        f"/api/v1/servers/{server['id']}/permission-templates", headers=owner
    )
    assert listed.status_code == 200
    assert [row["version"] for row in listed.json()] == [2, 1]

    applied = await client.post(
        f"/api/v1/permission-templates/{first.json()['id']}/apply", headers=owner
    )
    assert applied.status_code == 200, applied.text
    matrix = (
        await client.get(f"/api/v1/servers/{server['id']}/permissions", headers=owner)
    ).json()
    assert {
        "role_id": role_id,
        "permission": "KICK_MEMBERS",
        "state": "allow",
    } in matrix["items"]

    removed = await client.delete(
        f"/api/v1/permission-templates/{first.json()['id']}", headers=owner
    )
    assert removed.status_code == 204
    after = await client.get(
        f"/api/v1/servers/{server['id']}/permission-templates", headers=owner
    )
    assert len(after.json()) == 1
