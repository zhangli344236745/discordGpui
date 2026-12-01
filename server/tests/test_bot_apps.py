from httpx import AsyncClient

from tests.conftest import auth_headers, create_server


async def test_bot_app_publish_install_and_rotate(client: AsyncClient) -> None:
    owner = await auth_headers(client, "app-owner@example.com")
    created = await client.post(
        "/api/v1/apps",
        headers=owner,
        json={
            "name": "自动欢迎",
            "description": "新成员加入时发送欢迎消息",
            "icon_color": 0x57F287,
        },
    )
    assert created.status_code == 201, created.text
    app = created.json()
    assert app["client_secret"]
    assert app["published"] is False

    published = await client.patch(
        f"/api/v1/apps/{app['id']}", headers=owner, json={"published": True}
    )
    assert published.status_code == 200
    assert published.json()["published"] is True

    admin = await auth_headers(client, "app-admin@example.com")
    server = await create_server(client, admin, "安装应用服")
    install = await client.post(
        f"/api/v1/apps/{app['id']}/install/{server['id']}", headers=admin
    )
    assert install.status_code == 200, install.text
    assert install.json()["installed"] is True

    again = await client.post(
        f"/api/v1/apps/{app['id']}/install/{server['id']}", headers=admin
    )
    assert again.status_code == 200

    listed = await client.get("/api/v1/apps", headers=admin)
    assert any(item["id"] == app["id"] for item in listed.json())

    installations = await client.get(
        f"/api/v1/apps/{app['id']}/installations", headers=owner
    )
    assert installations.status_code == 200, installations.text
    assert [row["server_id"] for row in installations.json()] == [server["id"]]

    rotated = await client.post(
        f"/api/v1/apps/{app['id']}/installations/{server['id']}/token",
        headers=owner,
    )
    assert rotated.status_code == 200, rotated.text
    assert len(rotated.json()["token"]) == 64

    denied = await client.get(
        f"/api/v1/apps/{app['id']}/installations", headers=admin
    )
    assert denied.status_code == 404
