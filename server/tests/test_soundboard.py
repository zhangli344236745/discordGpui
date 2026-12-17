from httpx import AsyncClient

from app.db import SessionLocal
from app.ids import new_id
from app.models import Attachment
from tests.conftest import auth_headers, create_server, me


async def test_soundboard_upload_list_delete(client: AsyncClient) -> None:
    headers = await auth_headers(client, "sound-owner@example.com")
    user = await me(client, headers)
    server = await create_server(client, headers, "音板服")

    async with SessionLocal() as db:
        attachment = Attachment(
            id=new_id(),
            owner_id=user["id"],
            filename="ding.mp3",
            mime="audio/mpeg",
            size=1024,
            storage_key=f"{user['id']}/ding.mp3",
            uploaded=True,
        )
        db.add(attachment)
        await db.commit()
        attachment_id = attachment.id

    created = await client.post(
        f"/api/v1/servers/{server['id']}/soundboard",
        headers=headers,
        json={"name": "叮", "attachment_id": attachment_id},
    )
    assert created.status_code == 201, created.text
    sound = created.json()
    assert sound["name"] == "叮"
    assert sound["mime"] == "audio/mpeg"

    listed = await client.get(
        f"/api/v1/servers/{server['id']}/soundboard", headers=headers
    )
    assert [row["id"] for row in listed.json()] == [sound["id"]]

    duplicate = await client.post(
        f"/api/v1/servers/{server['id']}/soundboard",
        headers=headers,
        json={"name": "叮", "attachment_id": attachment_id},
    )
    assert duplicate.status_code == 409

    deleted = await client.delete(
        f"/api/v1/servers/{server['id']}/soundboard/{sound['id']}", headers=headers
    )
    assert deleted.status_code == 204
    listed = await client.get(
        f"/api/v1/servers/{server['id']}/soundboard", headers=headers
    )
    assert listed.json() == []


async def test_soundboard_play_permission_and_channel_validation(
    client: AsyncClient,
) -> None:
    from tests.conftest import add_member, register

    owner = await auth_headers(client, "soundplay-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "音板权限服")
    tree = (
        await client.get(f"/api/v1/servers/{server['id']}/channels", headers=owner)
    ).json()
    voice_id = next(c["id"] for c in tree["channels"] if c["kind"] == "voice")
    text_id = next(c["id"] for c in tree["channels"] if c["kind"] == "text")
    async with SessionLocal() as db:
        attachment = Attachment(
            id=new_id(),
            owner_id=owner_me["id"],
            filename="ding.mp3",
            mime="audio/mpeg",
            size=1024,
            storage_key=f"{owner_me['id']}/ding.mp3",
            uploaded=True,
        )
        db.add(attachment)
        await db.commit()
        attachment_id = attachment.id
    sound = (
        await client.post(
            f"/api/v1/servers/{server['id']}/soundboard",
            headers=owner,
            json={"name": "播放测试", "attachment_id": attachment_id},
        )
    ).json()

    bob_tokens = await register(client, "soundplay-bob@example.com")
    bob = {"Authorization": f"Bearer {bob_tokens['access_token']}"}
    bob_me = await me(client, bob)
    await add_member(server["id"], bob_me["id"])

    allowed = await client.post(
        f"/api/v1/channels/{voice_id}/soundboard/{sound['id']}/play", headers=bob
    )
    assert allowed.status_code == 200, allowed.text
    assert allowed.json()["name"] == "播放测试"

    role = (
        await client.post(
            f"/api/v1/servers/{server['id']}/roles",
            headers=owner,
            json={"name": "禁音板"},
        )
    ).json()
    await client.put(
        f"/api/v1/servers/{server['id']}/members/{bob_me['id']}/roles/{role['id']}",
        headers=owner,
        json={"assigned": True},
    )
    denied_matrix = await client.put(
        f"/api/v1/servers/{server['id']}/permissions",
        headers=owner,
        json={
            "items": [
                {
                    "role_id": role["id"],
                    "permission": "USE_SOUNDBOARD",
                    "state": "deny",
                }
            ]
        },
    )
    assert denied_matrix.status_code == 200, denied_matrix.text
    denied = await client.post(
        f"/api/v1/channels/{voice_id}/soundboard/{sound['id']}/play", headers=bob
    )
    assert denied.status_code == 403, denied.text
    perms = (
        await client.get(f"/api/v1/channels/{voice_id}/voice/permissions", headers=bob)
    ).json()
    assert perms["use_soundboard"] is False

    wrong_kind = await client.post(
        f"/api/v1/channels/{text_id}/soundboard/{sound['id']}/play", headers=owner
    )
    assert wrong_kind.status_code == 404
    missing = await client.post(
        f"/api/v1/channels/{voice_id}/soundboard/missing/play", headers=owner
    )
    assert missing.status_code == 404
