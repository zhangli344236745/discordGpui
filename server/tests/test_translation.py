from httpx import AsyncClient

from app.services import translation
from tests.conftest import auth_headers


async def test_translate_channel_and_cache(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    channel_id = world["channel"]["id"]
    sent = await client.post(
        f"/api/v1/channels/{channel_id}/messages",
        headers=alice,
        json={"content": "Hello world"},
    )
    assert sent.status_code == 201, sent.text
    message_id = sent.json()["id"]

    calls = []

    async def fake_translate(text: str, target: str) -> str:
        calls.append((text, target))
        return "你好，世界"

    original = translation.translate_text
    translation.translate_text = fake_translate
    try:
        first = await client.post(
            f"/api/v1/messages/{message_id}/translate",
            headers=alice,
            json={"target": "zh"},
        )
        assert first.status_code == 200, first.text
        assert first.json()["translation"] == "你好，世界"
        second = await client.post(
            f"/api/v1/messages/{message_id}/translate",
            headers=alice,
            json={"target": "zh"},
        )
        assert second.status_code == 200
        assert second.json()["translation"] == "你好，世界"
        assert calls == [("Hello world", "zh")]
    finally:
        translation.translate_text = original


async def test_translate_dm_members_only(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    dm_id = world["dm_id"]
    sent = await client.post(
        f"/api/v1/dms/{dm_id}/messages", headers=alice, json={"content": "hi"}
    )
    message_id = sent.json()["id"]

    async def fake_translate(text: str, target: str) -> str:
        return "嗨"

    original = translation.translate_text
    translation.translate_text = fake_translate
    try:
        ok = await client.post(
            f"/api/v1/messages/{message_id}/translate",
            headers=alice,
            json={"target": "zh"},
        )
        assert ok.status_code == 200, ok.text
    finally:
        translation.translate_text = original

    outsider = await auth_headers(client, "translate-outsider@example.com")
    denied = await client.post(
        f"/api/v1/messages/{message_id}/translate",
        headers=outsider,
        json={"target": "zh"},
    )
    assert denied.status_code == 404
