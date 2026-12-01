from httpx import AsyncClient

from app.db import SessionLocal
from app.ids import new_id
from app.models import Attachment
from tests.conftest import auth_headers, create_server, first_channel, me, register


async def _audio_attachment(user_id: str) -> str:
    async with SessionLocal() as db:
        row = Attachment(
            id=new_id(),
            owner_id=user_id,
            filename="voice.m4a",
            mime="audio/mp4",
            size=2048,
            storage_key=f"{user_id}/voice.m4a",
            uploaded=True,
        )
        db.add(row)
        await db.commit()
        return row.id


async def test_channel_and_group_voice_messages(client: AsyncClient) -> None:
    owner = await auth_headers(client, "voice-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "语音消息服")
    channel = await first_channel(client, owner, server["id"])
    file_id = await _audio_attachment(owner_me["id"])

    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 3200,
            "voice_waveform": [10, 40, 90, 30],
            "client_nonce": "voice-1",
        },
    )
    assert sent.status_code == 201, sent.text
    assert sent.json()["type"] == "voice"
    assert sent.json()["payload"]["duration_ms"] == 3200
    assert sent.json()["payload"]["waveform"] == [10, 40, 90, 30]

    tokens = await register(client, "voice-member@example.com")
    member = {"Authorization": f"Bearer {tokens['access_token']}"}
    member_me = await me(client, member)
    group = await client.post(
        "/api/v1/group-dms",
        headers=owner,
        json={"name": "语音群", "member_ids": [member_me["id"]]},
    )
    group_id = group.json()["id"]
    group_sent = await client.post(
        f"/api/v1/group-dms/{group_id}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 1800,
            "client_nonce": "voice-g1",
        },
    )
    assert group_sent.status_code == 201, group_sent.text
    assert group_sent.json()["type"] == "voice"
    assert group_sent.json()["payload"]["duration_ms"] == 1800
