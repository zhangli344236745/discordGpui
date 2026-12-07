from httpx import AsyncClient

from app.db import SessionLocal
from app.ids import new_id
from app.models import Attachment
from app.services.storage import storage
from tests.conftest import (
    auth_headers,
    create_channel,
    create_server,
    first_channel,
    make_dm,
    me,
    register,
)


async def _audio_attachment(user_id: str, key: str = "voice.m4a") -> str:
    storage.save(f"{user_id}/{key}", b"fake-voice-bytes")
    async with SessionLocal() as db:
        row = Attachment(
            id=new_id(),
            owner_id=user_id,
            filename="voice.m4a",
            mime="audio/mp4",
            size=2048,
            storage_key=f"{user_id}/{key}",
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


async def test_forward_voice_keeps_card_payload(client: AsyncClient) -> None:
    owner = await auth_headers(client, "voice-fwd@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "语音转发服")
    channel = await first_channel(client, owner, server["id"])
    target = await create_channel(client, owner, server["id"], "转发目标")
    file_id = await _audio_attachment(owner_me["id"], "forward.m4a")

    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 4100,
            "voice_waveform": [5, 25, 75, 100],
        },
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    member_tokens = await register(client, "voice-fwd-member@example.com")
    member = {"Authorization": f"Bearer {member_tokens['access_token']}"}
    member_me = await me(client, member)
    dm_id = await make_dm(owner_me["id"], member_me["id"])

    forwards = [
        {"target_channel_id": target["id"]},
        {"target_dm_id": dm_id},
    ]
    for body in forwards:
        resp = await client.post(
            f"/api/v1/messages/{message_id}/forward", headers=owner, json=body
        )
        assert resp.status_code == 201, resp.text
        data = resp.json()
        assert data["type"] == "voice"
        assert data["payload"]["duration_ms"] == 4100
        assert data["payload"]["waveform"] == [5, 25, 75, 100]
        assert data["payload"]["forward_from"]["channel"] == channel["name"]
        assert data["attachments"], "转发后应保留音频附件"
        assert data["attachments"][0]["mime"] == "audio/mp4"

    # 私信语音转发到频道：同样保留语音卡片与音频附件。
    dm_file = await _audio_attachment(owner_me["id"], "dm-voice.m4a")
    dm_sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [dm_file],
            "type": "voice",
            "payload": {"duration_ms": 2200, "waveform": [1, 50, 99]},
        },
    )
    assert dm_sent.status_code == 201, dm_sent.text
    assert dm_sent.json()["type"] == "voice", dm_sent.text
    dm_forward = await client.post(
        f"/api/v1/messages/{dm_sent.json()['id']}/forward",
        headers=owner,
        json={"target_channel_id": target["id"]},
    )
    assert dm_forward.status_code == 201, dm_forward.text
    dm_data = dm_forward.json()
    assert dm_data["type"] == "voice"
    assert dm_data["payload"]["duration_ms"] == 2200
    assert dm_data["payload"]["waveform"] == [1, 50, 99]
    assert dm_data["payload"]["forward_from"]["is_dm"] is True
    assert dm_data["attachments"], "私信语音转发后应保留音频附件"


async def test_voice_transcription_mock(client: AsyncClient) -> None:
    from app.services import transcription

    owner = await auth_headers(client, "voice-stt@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "转录服")
    channel = await first_channel(client, owner, server["id"])
    file_id = await _audio_attachment(owner_me["id"], "stt.m4a")
    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 1200,
        },
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    async def fake_transcribe(data: bytes, filename: str, mime: str) -> str:
        assert data == b"fake-voice-bytes"
        return "这是一条测试转录"

    original = transcription.transcribe_audio
    transcription.transcribe_audio = fake_transcribe
    try:
        first = await client.post(
            f"/api/v1/messages/{message_id}/transcribe", headers=owner
        )
        assert first.status_code == 200, first.text
        assert first.json()["transcript"] == "这是一条测试转录"
        second = await client.post(
            f"/api/v1/messages/{message_id}/transcribe", headers=owner
        )
        assert second.status_code == 200
        assert second.json()["transcript"] == "这是一条测试转录"
    finally:
        transcription.transcribe_audio = original


async def test_voice_transcript_edit_permissions(client: AsyncClient) -> None:
    from app.models import ServerMember

    owner = await auth_headers(client, "voice-transcript-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "语音转写服")
    channel = await first_channel(client, owner, server["id"])
    file_id = await _audio_attachment(owner_me["id"], "transcript.m4a")

    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 2000,
        },
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    edited = await client.put(
        f"/api/v1/messages/{message_id}/transcript",
        headers=owner,
        json={"transcript": "修正后的转写文本"},
    )
    assert edited.status_code == 200, edited.text
    assert edited.json()["payload"]["transcript"] == "修正后的转写文本"
    fetched = await client.get(f"/api/v1/messages/{message_id}", headers=owner)
    assert fetched.json()["payload"]["transcript"] == "修正后的转写文本"

    member_tokens = await register(client, "voice-transcript-member@example.com")
    member = {"Authorization": f"Bearer {member_tokens['access_token']}"}
    member_me = await me(client, member)
    async with SessionLocal() as db:
        db.add(ServerMember(server_id=server["id"], user_id=member_me["id"], nickname=""))
        await db.commit()
    denied = await client.put(
        f"/api/v1/messages/{message_id}/transcript",
        headers=member,
        json={"transcript": "越权修改"},
    )
    assert denied.status_code == 403

    text = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={"content": "普通文本"},
    )
    invalid = await client.put(
        f"/api/v1/messages/{text.json()['id']}/transcript",
        headers=owner,
        json={"transcript": "不应成功"},
    )
    assert invalid.status_code == 400


async def test_voice_message_tags(client: AsyncClient) -> None:
    from app.models import ServerMember

    owner = await auth_headers(client, "voice-tags-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "语音标签服")
    channel = await first_channel(client, owner, server["id"])
    file_id = await _audio_attachment(owner_me["id"], "tags.m4a")

    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 1500,
        },
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    tagged = await client.put(
        f"/api/v1/messages/{message_id}/voice-tags",
        headers=owner,
        json={"tags": ["重要", "待办", "重要"]},
    )
    assert tagged.status_code == 200, tagged.text
    assert tagged.json()["payload"]["tags"] == ["重要", "待办"]

    too_long = await client.put(
        f"/api/v1/messages/{message_id}/voice-tags",
        headers=owner,
        json={"tags": ["0123456789abc"]},
    )
    assert too_long.status_code == 400

    text = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={"content": "普通文本"},
    )
    invalid = await client.put(
        f"/api/v1/messages/{text.json()['id']}/voice-tags",
        headers=owner,
        json={"tags": ["重要"]},
    )
    assert invalid.status_code == 400

    member_tokens = await register(client, "voice-tags-member@example.com")
    member = {"Authorization": f"Bearer {member_tokens['access_token']}"}
    member_me = await me(client, member)
    async with SessionLocal() as db:
        db.add(ServerMember(server_id=server["id"], user_id=member_me["id"], nickname=""))
        await db.commit()
    denied = await client.put(
        f"/api/v1/messages/{message_id}/voice-tags",
        headers=member,
        json={"tags": ["越权"]},
    )
    assert denied.status_code == 403


async def test_voice_reminder_preview(client: AsyncClient) -> None:
    owner = await auth_headers(client, "voice-reminder-owner@example.com")
    owner_me = await me(client, owner)
    server = await create_server(client, owner, "语音提醒服")
    channel = await first_channel(client, owner, server["id"])
    file_id = await _audio_attachment(owner_me["id"], "reminder.m4a")
    sent = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={
            "content": "",
            "attachment_ids": [file_id],
            "voice_duration_ms": 65000,
        },
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]
    await client.put(
        f"/api/v1/messages/{message_id}/transcript",
        headers=owner,
        json={"transcript": "十分钟后开会"},
    )
    await client.put(
        f"/api/v1/messages/{message_id}/voice-tags",
        headers=owner,
        json={"tags": ["待办"]},
    )

    reminder = await client.post(
        "/api/v1/reminders",
        headers=owner,
        json={"kind": "channel", "message_id": message_id, "minutes": 5},
    )
    assert reminder.status_code == 201, reminder.text
    body = reminder.json()["body"]
    assert "语音 1:05" in body
    assert "十分钟后开会" in body
    assert "#待办" in body
