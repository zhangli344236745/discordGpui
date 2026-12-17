from httpx import AsyncClient

from app.db import SessionLocal
from app.models import ServerMember
from tests.conftest import (
    auth_headers,
    create_channel,
    create_server,
    me,
    register,
)


async def _member(client: AsyncClient, email: str, server_id: str) -> tuple[dict, dict]:
    tokens = await register(client, email)
    headers = {"Authorization": f"Bearer {tokens['access_token']}"}
    user = await me(client, headers)
    async with SessionLocal() as db:
        db.add(ServerMember(server_id=server_id, user_id=user["id"]))
        await db.commit()
    return headers, user


async def test_stage_start_request_promote_and_end(
    client: AsyncClient, monkeypatch
) -> None:
    from app.livekit import rooms as livekit_rooms

    muted_calls = []

    async def fake_mute(room, identity, muted, transport=None):
        muted_calls.append((room, identity, muted))
        return True

    monkeypatch.setattr(livekit_rooms, "mute_published_track", fake_mute)
    owner = await auth_headers(client, "stage-owner@example.com")
    server = await create_server(client, owner, "Stage 服")
    channel = await create_channel(client, owner, server["id"], name="舞台", kind="stage")
    member, member_me = await _member(client, "stage-member@example.com", server["id"])

    started = await client.post(
        f"/api/v1/channels/{channel['id']}/stage",
        headers=owner,
        json={"topic": "发布说明"},
    )
    assert started.status_code == 201, started.text
    stage = started.json()["stage"]
    assert stage["topic"] == "发布说明"
    assert [row["role"] for row in stage["members"]] == ["speaker"]

    joined = await client.post(f"/api/v1/stages/{stage['id']}/join", headers=member)
    assert joined.status_code == 204
    assert muted_calls and muted_calls[-1][1] == member_me["id"]
    assert muted_calls[-1][2] is True
    requested = await client.post(f"/api/v1/stages/{stage['id']}/request", headers=member)
    assert requested.status_code == 204

    current = await client.get(
        f"/api/v1/channels/{channel['id']}/stage", headers=owner
    )
    assert current.json()["stage"]["requests"][0]["id"] == member_me["id"]

    promoted = await client.post(
        f"/api/v1/stages/{stage['id']}/speakers/{member_me['id']}",
        headers=owner,
        json={"role": "speaker"},
    )
    assert promoted.status_code == 204
    assert muted_calls[-1][1] == member_me["id"]
    assert muted_calls[-1][2] is False
    current = await client.get(
        f"/api/v1/channels/{channel['id']}/stage", headers=owner
    )
    speaker_ids = {row["id"] for row in current.json()["stage"]["speakers"]}
    assert member_me["id"] in speaker_ids

    demoted = await client.post(
        f"/api/v1/stages/{stage['id']}/speakers/{member_me['id']}",
        headers=owner,
        json={"role": "audience"},
    )
    assert demoted.status_code == 204
    assert muted_calls[-1][2] is True

    ended = await client.post(f"/api/v1/stages/{stage['id']}/end", headers=owner)
    assert ended.status_code == 204
    empty = await client.get(
        f"/api/v1/channels/{channel['id']}/stage", headers=owner
    )
    assert empty.json()["stage"] is None


async def test_stage_request_to_speak_permission_and_host_manage(
    client: AsyncClient, monkeypatch
) -> None:
    from app.livekit import rooms as livekit_rooms

    async def fake_mute(room, identity, muted, transport=None):
        return True

    monkeypatch.setattr(livekit_rooms, "mute_published_track", fake_mute)
    owner = await auth_headers(client, "stageperm-owner@example.com")
    server = await create_server(client, owner, "Stage 权限服")
    channel = await create_channel(
        client, owner, server["id"], name="权限舞台", kind="stage"
    )
    member, member_me = await _member(
        client, "stageperm-member@example.com", server["id"]
    )
    started = await client.post(
        f"/api/v1/channels/{channel['id']}/stage",
        headers=owner,
        json={"topic": "权限说明"},
    )
    stage = started.json()["stage"]
    await client.post(f"/api/v1/stages/{stage['id']}/join", headers=member)

    role = await client.post(
        f"/api/v1/servers/{server['id']}/roles",
        headers=owner,
        json={"name": "禁发言"},
    )
    role_id = role.json()["id"]
    assigned = await client.put(
        f"/api/v1/servers/{server['id']}/members/{member_me['id']}/roles/{role_id}",
        headers=owner,
        json={"assigned": True},
    )
    assert assigned.status_code == 200, assigned.text
    denied_matrix = await client.put(
        f"/api/v1/servers/{server['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {
                    "role_id": role_id,
                    "permission": "REQUEST_TO_SPEAK",
                    "state": "deny",
                }
            ]
        },
    )
    assert denied_matrix.status_code == 200, denied_matrix.text
    denied = await client.post(
        f"/api/v1/stages/{stage['id']}/request", headers=member
    )
    assert denied.status_code == 403, denied.text

    allowed_matrix = await client.put(
        f"/api/v1/servers/{server['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {
                    "role_id": role_id,
                    "permission": "REQUEST_TO_SPEAK",
                    "state": "allow",
                }
            ]
        },
    )
    assert allowed_matrix.status_code == 200, allowed_matrix.text
    requested = await client.post(
        f"/api/v1/stages/{stage['id']}/request", headers=member
    )
    assert requested.status_code == 204, requested.text

    # 主持人直接邀请尚未申请的听众发言，再降为听众。
    other, other_me = await _member(
        client, "stageperm-other@example.com", server["id"]
    )
    await client.post(f"/api/v1/stages/{stage['id']}/join", headers=other)
    invited = await client.post(
        f"/api/v1/stages/{stage['id']}/speakers/{other_me['id']}",
        headers=owner,
        json={"role": "speaker"},
    )
    assert invited.status_code == 204, invited.text
    current = (
        await client.get(f"/api/v1/channels/{channel['id']}/stage", headers=owner)
    ).json()["stage"]
    assert other_me["id"] in {row["id"] for row in current["speakers"]}
    demoted = await client.post(
        f"/api/v1/stages/{stage['id']}/speakers/{other_me['id']}",
        headers=owner,
        json={"role": "audience"},
    )
    assert demoted.status_code == 204, demoted.text
    current = (
        await client.get(f"/api/v1/channels/{channel['id']}/stage", headers=owner)
    ).json()["stage"]
    assert other_me["id"] in {row["id"] for row in current["audience"]}
