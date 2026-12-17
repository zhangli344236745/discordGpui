import jwt
from httpx import AsyncClient

from app.config import settings
from tests.conftest import add_member, auth_headers, register


async def _voice_channel(client: AsyncClient, headers: dict) -> tuple[str, str]:
    server = (await client.post("/api/v1/servers", headers=headers, json={"name": "语音服"})).json()
    tree = (await client.get(f"/api/v1/servers/{server['id']}/channels", headers=headers)).json()
    channel = next(c for c in tree["channels"] if c["kind"] == "voice")
    return server["id"], channel["id"]


async def test_join_voice_returns_livekit_token(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    server_id, channel_id = await _voice_channel(client, headers)

    resp = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=headers)
    assert resp.status_code == 200, resp.text
    body = resp.json()

    assert body["room"] == f"srv:{server_id}:{channel_id}"
    assert body["url"] == settings.livekit_url
    claims = jwt.decode(body["token"], settings.livekit_api_secret, algorithms=["HS256"])
    assert claims["iss"] == settings.livekit_api_key
    assert claims["video"]["room"] == body["room"]
    assert claims["video"]["roomJoin"] is True
    assert claims["video"]["canPublish"] is True

    assert len(body["participants"]) == 1
    assert body["participants"][0]["mic"] is True
    assert body["participants"][0]["deaf"] is False
    assert body["participants"][0]["server_deaf"] is False
    assert body["participants"][0]["server_muted"] is False


async def test_voice_state_and_leave(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    _, channel_id = await _voice_channel(client, headers)
    room = (await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=headers)).json()["room"]

    muted = await client.put(
        f"/api/v1/voice/{room}/me",
        headers=headers,
        json={"mic": False, "deaf": True},
    )
    assert muted.status_code == 204

    participants = (await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=headers)).json()
    assert participants[0]["mic"] is False
    assert participants[0]["deaf"] is True

    restored = await client.put(
        f"/api/v1/voice/{room}/me",
        headers=headers,
        json={"mic": True, "deaf": False},
    )
    assert restored.status_code == 204
    participants = (await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=headers)).json()
    assert participants[0]["mic"] is True
    assert participants[0]["deaf"] is False

    left = await client.post(f"/api/v1/channels/{channel_id}/voice/leave", headers=headers)
    assert left.status_code == 204
    empty = (await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=headers)).json()
    assert empty == []


async def test_join_text_channel_as_voice_fails(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    server = (await client.post("/api/v1/servers", headers=headers, json={"name": "文字服"})).json()
    tree = (await client.get(f"/api/v1/servers/{server['id']}/channels", headers=headers)).json()
    text_channel = next(c["id"] for c in tree["channels"] if c["kind"] == "text")

    resp = await client.post(f"/api/v1/channels/{text_channel}/voice/join", headers=headers)
    assert resp.status_code == 404


async def test_gateway_rejects_bad_token() -> None:
    """WebSocket 鉴权失败时不应拿到用户对象。"""
    from app.realtime.gateway import _authorize

    assert await _authorize("not-a-token") is None


async def test_voice_permissions_for_owner(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    _, channel_id = await _voice_channel(client, headers)
    resp = await client.get(f"/api/v1/channels/{channel_id}/voice/permissions", headers=headers)
    assert resp.status_code == 200, resp.text
    assert resp.json() == {
        "manage_channels": True,
        "mute_members": True,
        "deafen_members": True,
        "move_members": True,
        "use_soundboard": True,
    }



async def test_voice_moderation_permissions_and_server_deafen(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)
    # 使用同一服务器下新建的语音频道，避免混淆
    channel_id = (
        await client.post(
            f"/api/v1/servers/{server_id}/channels",
            headers=alice,
            json={"name": "治理语音", "kind": "voice"},
        )
    ).json()["id"]
    room = (
        await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=alice)
    ).json()["room"]

    target_tokens = await register(client, "voice-target@example.com")
    target = {"Authorization": f"Bearer {target_tokens['access_token']}"}
    target_id = (await client.get("/api/v1/users/@me", headers=target)).json()["id"]
    await add_member(server_id, target_id)
    joined = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=target)
    assert joined.status_code == 200, joined.text
    assert next(p for p in joined.json()["participants"] if p["user_id"] == target_id)[
        "server_deaf"
    ] is False

    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=alice, json={"name": "语音版主"}
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["id"]
    assigned = await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}",
        headers=alice,
        json={"assigned": True},
    )
    assert assigned.status_code == 200, assigned.text
    grant = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "MUTE_MEMBERS", "state": "allow"}
            ]
        },
    )
    assert grant.status_code == 200, grant.text

    perms = await client.get(f"/api/v1/channels/{channel_id}/voice/permissions", headers=bob)
    assert perms.json() == {
        "manage_channels": False,
        "mute_members": True,
        "deafen_members": False,
        "move_members": False,
        "use_soundboard": True,
    }
    muted = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "mute"},
    )
    assert muted.status_code == 200, muted.text
    participants = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    target_row = next(p for p in participants if p["user_id"] == target_id)
    assert target_row["mic"] is False
    assert target_row["server_muted"] is True
    assert target_row["server_deaf"] is False

    need_deafen = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "deafen"},
    )
    assert need_deafen.status_code == 403, need_deafen.text
    need_remove = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "remove"},
    )
    assert need_remove.status_code == 403, need_remove.text

    grant2 = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "MUTE_MEMBERS", "state": "allow"},
                {"role_id": role_id, "permission": "DEAFEN_MEMBERS", "state": "allow"},
            ]
        },
    )
    assert grant2.status_code == 200, grant2.text
    deafened = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "deafen"},
    )
    assert deafened.status_code == 200, deafened.text
    participants = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    assert next(p for p in participants if p["user_id"] == target_id)["server_deaf"] is True

    # 本人状态上报不会清除管理员 Deafen
    self_update = await client.put(
        f"/api/v1/voice/{room}/me",
        headers=target,
        json={"deaf": False, "mic": True},
    )
    assert self_update.status_code == 204, self_update.text
    participants = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    target_row = next(p for p in participants if p["user_id"] == target_id)
    assert target_row["server_deaf"] is True
    assert target_row["server_muted"] is True
    assert target_row["mic"] is False

    undeafened = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "undeafen"},
    )
    assert undeafened.status_code == 200, undeafened.text
    participants = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    target_row = next(p for p in participants if p["user_id"] == target_id)
    assert target_row["server_deaf"] is False
    assert target_row["server_muted"] is True

    unmuted = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "unmute"},
    )
    assert unmuted.status_code == 200, unmuted.text
    participants = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    target_row = next(p for p in participants if p["user_id"] == target_id)
    assert target_row["server_muted"] is False
    assert target_row["mic"] is True

    # MOVE_MEMBERS：可移动/移出成员；未授予前 403
    grant3 = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={
            "items": [
                {"role_id": role_id, "permission": "MUTE_MEMBERS", "state": "allow"},
                {"role_id": role_id, "permission": "DEAFEN_MEMBERS", "state": "allow"},
                {"role_id": role_id, "permission": "MOVE_MEMBERS", "state": "allow"},
            ]
        },
    )
    assert grant3.status_code == 200, grant3.text
    perms = await client.get(f"/api/v1/channels/{channel_id}/voice/permissions", headers=bob)
    assert perms.json()["move_members"] is True

    text_channel = (
        await client.get(f"/api/v1/servers/{server_id}/channels", headers=alice)
    ).json()["channels"]
    text_id = next(c["id"] for c in text_channel if c["kind"] == "text")
    target_voice = (
        await client.post(
            f"/api/v1/servers/{server_id}/channels",
            headers=alice,
            json={"name": "目标语音", "kind": "voice"},
        )
    ).json()
    same = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "move", "channel_id": channel_id},
    )
    assert same.status_code == 400
    invalid = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "move", "channel_id": text_id},
    )
    assert invalid.status_code == 404
    moved = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "move", "channel_id": target_voice["id"]},
    )
    assert moved.status_code == 200, moved.text
    assert moved.json()["action"] == "move"
    old_rows = (
        await client.get(f"/api/v1/channels/{channel_id}/voice/participants", headers=bob)
    ).json()
    assert all(p["user_id"] != target_id for p in old_rows)
    joined_new = await client.post(
        f"/api/v1/channels/{target_voice['id']}/voice/join", headers=target
    )
    assert joined_new.status_code == 200, joined_new.text
    assert any(p["user_id"] == target_id for p in joined_new.json()["participants"])


async def test_voice_channel_user_limit(client: AsyncClient) -> None:
    owner = await auth_headers(client, "vlim-owner@example.com")
    server_id, _default_voice = await _voice_channel(client, owner)
    created = await client.post(
        f"/api/v1/servers/{server_id}/channels",
        headers=owner,
        json={"name": "限流语音", "kind": "voice", "user_limit": 2},
    )
    assert created.status_code == 201, created.text
    channel = created.json()
    assert channel["user_limit"] == 2
    channel_id = channel["id"]

    tree = (await client.get(f"/api/v1/servers/{server_id}/channels", headers=owner)).json()
    assert next(c for c in tree["channels"] if c["id"] == channel_id)["user_limit"] == 2

    text = await client.post(
        f"/api/v1/servers/{server_id}/channels",
        headers=owner,
        json={"name": "普通文字", "kind": "text"},
    )
    assert text.status_code == 201, text.text
    non_voice = await client.patch(
        f"/api/v1/channels/{text.json()['id']}",
        headers=owner,
        json={"user_limit": 2},
    )
    assert non_voice.status_code == 400
    invalid = await client.patch(
        f"/api/v1/channels/{channel_id}", headers=owner, json={"user_limit": 100}
    )
    assert invalid.status_code == 422
    created_non_voice = await client.post(
        f"/api/v1/servers/{server_id}/channels",
        headers=owner,
        json={"name": "限流文字", "kind": "text", "user_limit": 2},
    )
    assert created_non_voice.status_code == 400

    bob_tokens = await register(client, "vlim-bob@example.com")
    bob = {"Authorization": f"Bearer {bob_tokens['access_token']}"}
    bob_id = (await client.get("/api/v1/users/@me", headers=bob)).json()["id"]
    await add_member(server_id, bob_id)
    carol_tokens = await register(client, "vlim-carol@example.com")
    carol = {"Authorization": f"Bearer {carol_tokens['access_token']}"}
    carol_id = (await client.get("/api/v1/users/@me", headers=carol)).json()["id"]
    await add_member(server_id, carol_id)

    first = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=owner)
    assert first.status_code == 200, first.text
    second = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=bob)
    assert second.status_code == 200, second.text
    full = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=carol)
    assert full.status_code == 409, full.text
    refresh = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=owner)
    assert refresh.status_code == 200, refresh.text

    left = await client.post(f"/api/v1/channels/{channel_id}/voice/leave", headers=owner)
    assert left.status_code == 204
    joined = await client.post(f"/api/v1/channels/{channel_id}/voice/join", headers=carol)
    assert joined.status_code == 200, joined.text


async def test_voice_channel_status_permissions_and_validation(
    client: AsyncClient,
) -> None:
    owner = await auth_headers(client, "vstatus-owner@example.com")
    server_id, voice_id = await _voice_channel(client, owner)
    text = (
        await client.post(
            f"/api/v1/servers/{server_id}/channels",
            headers=owner,
            json={"name": "状态文字", "kind": "text"},
        )
    ).json()

    set_status = await client.patch(
        f"/api/v1/channels/{voice_id}/voice-status",
        headers=owner,
        json={"status": "  周五 8 点开黑  "},
    )
    assert set_status.status_code == 200, set_status.text
    assert set_status.json()["voice_status"] == "周五 8 点开黑"
    tree = (await client.get(f"/api/v1/servers/{server_id}/channels", headers=owner)).json()
    assert next(c for c in tree["channels"] if c["id"] == voice_id)["voice_status"] == "周五 8 点开黑"

    cleared = await client.patch(
        f"/api/v1/channels/{voice_id}/voice-status",
        headers=owner,
        json={"status": "   "},
    )
    assert cleared.status_code == 200, cleared.text
    assert cleared.json()["voice_status"] == ""

    text_denied = await client.patch(
        f"/api/v1/channels/{text['id']}/voice-status",
        headers=owner,
        json={"status": "不可设置"},
    )
    assert text_denied.status_code == 404
    too_long = await client.patch(
        f"/api/v1/channels/{voice_id}/voice-status",
        headers=owner,
        json={"status": "x" * 101},
    )
    assert too_long.status_code == 422

    bob_tokens = await register(client, "vstatus-bob@example.com")
    bob = {"Authorization": f"Bearer {bob_tokens['access_token']}"}
    bob_id = (await client.get("/api/v1/users/@me", headers=bob)).json()["id"]
    await add_member(server_id, bob_id)
    denied = await client.patch(
        f"/api/v1/channels/{voice_id}/voice-status",
        headers=bob,
        json={"status": "越权设置"},
    )
    assert denied.status_code == 403

    role = await client.post(
        f"/api/v1/servers/{server_id}/roles", headers=owner, json={"name": "状态版主"}
    )
    role_id = role.json()["id"]
    assigned = await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{role_id}",
        headers=owner,
        json={"assigned": True},
    )
    assert assigned.status_code == 200, assigned.text
    grant = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=owner,
        json={
            "items": [
                {
                    "role_id": role_id,
                    "permission": "SET_VOICE_CHANNEL_STATUS",
                    "state": "allow",
                }
            ]
        },
    )
    assert grant.status_code == 200, grant.text
    allowed = await client.patch(
        f"/api/v1/channels/{voice_id}/voice-status",
        headers=bob,
        json={"status": "版主设置"},
    )
    assert allowed.status_code == 200, allowed.text
    assert allowed.json()["voice_status"] == "版主设置"


async def test_voice_moderation_respects_role_hierarchy(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)
    voice = (
        await client.post(
            f"/api/v1/servers/{server_id}/channels",
            headers=alice,
            json={"name": "层级语音", "kind": "voice"},
        )
    ).json()
    owner_join = await client.post(
        f"/api/v1/channels/{voice['id']}/voice/join", headers=alice
    )
    room = owner_join.json()["room"]
    target_tokens = await register(client, "hier-target@example.com")
    target = {"Authorization": f"Bearer {target_tokens['access_token']}"}
    target_id = (await client.get("/api/v1/users/@me", headers=target)).json()["id"]
    await add_member(server_id, target_id)
    await client.post(f"/api/v1/channels/{voice['id']}/voice/join", headers=target)

    moderator_role = (
        await client.post(
            f"/api/v1/servers/{server_id}/roles",
            headers=alice,
            json={"name": "低角色版主"},
        )
    ).json()
    high_role = (
        await client.post(
            f"/api/v1/servers/{server_id}/roles",
            headers=alice,
            json={"name": "高角色", "position": 50},
        )
    ).json()
    await client.put(
        f"/api/v1/servers/{server_id}/members/{bob_id}/roles/{moderator_role['id']}",
        headers=alice,
        json={"assigned": True},
    )
    await client.put(
        f"/api/v1/servers/{server_id}/members/{target_id}/roles/{high_role['id']}",
        headers=alice,
        json={"assigned": True},
    )
    grant = await client.put(
        f"/api/v1/servers/{server_id}/permissions",
        headers=alice,
        json={
            "items": [
                {"role_id": moderator_role["id"], "permission": "MUTE_MEMBERS", "state": "allow"},
                {"role_id": moderator_role["id"], "permission": "DEAFEN_MEMBERS", "state": "allow"},
                {"role_id": moderator_role["id"], "permission": "MOVE_MEMBERS", "state": "allow"},
            ]
        },
    )
    assert grant.status_code == 200, grant.text

    for action in ("mute", "deafen", "camera_off", "remove"):
        denied = await client.patch(
            f"/api/v1/voice/{room}/participants/{target_id}",
            headers=bob,
            json={"action": action},
        )
        assert denied.status_code == 403, (action, denied.text)
    denied_move = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=bob,
        json={"action": "move", "channel_id": voice["id"]},
    )
    assert denied_move.status_code == 403, denied_move.text

    # 所有者不受层级限制；操作自己也不被层级拒绝
    owner_mute = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=alice,
        json={"action": "mute"},
    )
    assert owner_mute.status_code == 200, owner_mute.text
    owner_unmute = await client.patch(
        f"/api/v1/voice/{room}/participants/{target_id}",
        headers=alice,
        json={"action": "unmute"},
    )
    assert owner_unmute.status_code == 200, owner_unmute.text
    owner_id = world["alice_user"]["id"]
    self_mute = await client.patch(
        f"/api/v1/voice/{room}/participants/{owner_id}",
        headers=alice,
        json={"action": "mute"},
    )
    assert self_mute.status_code == 200, self_mute.text
