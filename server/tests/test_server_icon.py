import io

from httpx import AsyncClient
from PIL import Image

from tests.conftest import add_member


async def test_server_icon_upload_and_remove(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    image = Image.new("RGB", (64, 64), (88, 101, 242))
    buffer = io.BytesIO()
    image.save(buffer, format="PNG")
    data = buffer.getvalue()
    init = await client.post(
        "/api/v1/uploads",
        headers=alice,
        json={"filename": "server.png", "size": len(data), "mime": "image/png"},
    )
    assert init.status_code == 201, init.text
    put = await client.put(init.json()["upload_url"], headers=alice, content=data)
    assert put.status_code == 204, put.text

    denied = await client.post(
        f"/api/v1/servers/{server_id}/icon",
        headers=bob,
        json={"attachment_id": init.json()["file_id"]},
    )
    assert denied.status_code == 403

    set_icon = await client.post(
        f"/api/v1/servers/{server_id}/icon",
        headers=alice,
        json={"attachment_id": init.json()["file_id"]},
    )
    assert set_icon.status_code == 200, set_icon.text
    assert set_icon.json()["icon_url"].startswith("http")

    server = next(
        item
        for item in (await client.get("/api/v1/servers", headers=alice)).json()
        if item["id"] == server_id
    )
    assert server["icon_url"] == set_icon.json()["icon_url"]

    removed = await client.delete(f"/api/v1/servers/{server_id}/icon", headers=alice)
    assert removed.status_code == 204
    server = next(
        item
        for item in (await client.get("/api/v1/servers", headers=alice)).json()
        if item["id"] == server_id
    )
    assert server["icon_url"] == ""

    banner = await client.post(
        f"/api/v1/servers/{server_id}/banner",
        headers=alice,
        json={"attachment_id": init.json()["file_id"]},
    )
    assert banner.status_code == 200, banner.text
    assert banner.json()["banner_url"].startswith("http")
    server = next(
        item
        for item in (await client.get("/api/v1/servers", headers=alice)).json()
        if item["id"] == server_id
    )
    assert server["banner_url"] == banner.json()["banner_url"]

    cleared = await client.delete(
        f"/api/v1/servers/{server_id}/banner", headers=alice
    )
    assert cleared.status_code == 204
    server = next(
        item
        for item in (await client.get("/api/v1/servers", headers=alice)).json()
        if item["id"] == server_id
    )
    assert server["banner_url"] == ""
