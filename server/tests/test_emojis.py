import io

from httpx import AsyncClient
from PIL import Image

from tests.conftest import auth_headers, create_server


def _png() -> bytes:
    image = Image.new("RGB", (64, 64), (80, 120, 220))
    buffer = io.BytesIO()
    image.save(buffer, format="PNG")
    return buffer.getvalue()


async def _upload(client: AsyncClient, headers: dict) -> str:
    data = _png()
    init = await client.post(
        "/api/v1/uploads",
        headers=headers,
        json={"filename": "smile.png", "size": len(data), "mime": "image/png"},
    )
    assert init.status_code == 201, init.text
    file_id = init.json()["file_id"]
    put = await client.put(init.json()["upload_url"], headers=headers, content=data)
    assert put.status_code == 204, put.text
    return file_id


async def test_emoji_upload_list_and_delete(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    server = await create_server(client, headers)
    file_id = await _upload(client, headers)

    created = await client.post(
        f"/api/v1/servers/{server['id']}/emojis",
        headers=headers,
        json={"name": "smile", "attachment_id": file_id},
    )
    assert created.status_code == 201, created.text
    emoji = created.json()
    assert emoji["name"] == "smile"
    assert emoji["url"].endswith(".png")

    listed = await client.get(f"/api/v1/servers/{server['id']}/emojis", headers=headers)
    assert [item["name"] for item in listed.json()] == ["smile"]

    duplicate = await client.post(
        f"/api/v1/servers/{server['id']}/emojis",
        headers=headers,
        json={"name": "smile", "attachment_id": file_id},
    )
    assert duplicate.status_code == 409

    removed = await client.delete(
        f"/api/v1/servers/{server['id']}/emojis/{emoji['id']}", headers=headers
    )
    assert removed.status_code == 204
    listed = await client.get(f"/api/v1/servers/{server['id']}/emojis", headers=headers)
    assert listed.json() == []


async def test_emoji_requires_image_and_manage_server(client: AsyncClient) -> None:
    headers = await auth_headers(client)
    server = await create_server(client, headers)
    file_id = await _upload(client, headers)

    bad_name = await client.post(
        f"/api/v1/servers/{server['id']}/emojis",
        headers=headers,
        json={"name": "Bad Name", "attachment_id": file_id},
    )
    assert bad_name.status_code == 422
