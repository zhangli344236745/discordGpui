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
