from httpx import AsyncClient

from app.config import settings
from tests.conftest import auth_headers, create_server


async def test_bot_app_publish_install_and_rotate(client: AsyncClient) -> None:
    owner = await auth_headers(client, "app-owner@example.com")
    created = await client.post(
        "/api/v1/apps",
        headers=owner,
        json={
            "name": "自动欢迎",
            "description": "新成员加入服务器时自动发送欢迎消息并分配身份组",
            "icon_color": 0x57F287,
        },
    )
    assert created.status_code == 201, created.text
    app = created.json()
    assert app["client_secret"]
    assert app["published"] is False

    submitted = await client.patch(
        f"/api/v1/apps/{app['id']}", headers=owner, json={"published": True}
    )
    assert submitted.status_code == 200
    assert submitted.json()["published"] is False
    assert submitted.json()["review_status"] == "pending"

    reviewer = await auth_headers(client, "app-reviewer@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-reviewer@example.com"
    try:
        queue = await client.get("/api/v1/admin/bot-apps", headers=reviewer)
        assert queue.status_code == 200, queue.text
        assert [item["id"] for item in queue.json()] == [app["id"]]

        not_reviewer = await client.get("/api/v1/admin/bot-apps", headers=owner)
        assert not_reviewer.status_code == 403

        approved = await client.post(
            f"/api/v1/admin/bot-apps/{app['id']}/review",
            headers=reviewer,
            json={"decision": "approve"},
        )
        assert approved.status_code == 200, approved.text
        assert approved.json()["published"] is True
        assert approved.json()["review_status"] == "approved"
    finally:
        settings.platform_admin_emails = original_admins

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


async def test_bot_app_reject_and_resubmit(client: AsyncClient) -> None:
    owner = await auth_headers(client, "app-owner2@example.com")
    reviewer = await auth_headers(client, "app-reviewer2@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-reviewer2@example.com"
    try:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": "待审应用",
                "description": "这是一个描述足够长、可以进入审核队列的示例应用",
                "category": "utility",
                "website_url": "https://example.com/app",
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert app["review_status"] == "draft"

        submitted = await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        assert submitted.status_code == 200, submitted.text
        assert submitted.json()["review_status"] == "pending"

        rejected = await client.post(
            f"/api/v1/admin/bot-apps/{app['id']}/review",
            headers=reviewer,
            json={"decision": "reject", "note": "描述需要补充隐私说明"},
        )
        assert rejected.status_code == 200, rejected.text
        assert rejected.json()["review_status"] == "rejected"
        assert rejected.json()["published"] is False

        mine = await client.get("/api/v1/apps/mine", headers=owner)
        row = next(item for item in mine.json() if item["id"] == app["id"])
        assert row["review_note"] == "描述需要补充隐私说明"

        again = await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        assert again.status_code == 200
        assert again.json()["review_status"] == "pending"

        no_note = await client.post(
            f"/api/v1/admin/bot-apps/{app['id']}/review",
            headers=reviewer,
            json={"decision": "reject"},
        )
        assert no_note.status_code == 400
    finally:
        settings.platform_admin_emails = original_admins


async def test_bot_app_permissions_and_directory_search(client: AsyncClient) -> None:
    owner = await auth_headers(client, "app-perm-owner@example.com")
    reviewer = await auth_headers(client, "app-perm-reviewer@example.com")
    admin = await auth_headers(client, "app-perm-admin@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-perm-reviewer@example.com"
    try:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": "搜索测试机器人",
                "description": "用于验证权限清单与应用目录搜索排序的示例机器人",
                "category": "utility",
                "scopes": ["bot", "applications.commands"],
                "permissions": ["SEND_MESSAGES", "EMBED_LINKS", "VIEW_CHANNEL"],
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert app["scopes"] == ["bot", "applications.commands"]
        assert app["permissions"] == ["SEND_MESSAGES", "EMBED_LINKS", "VIEW_CHANNEL"]

        submitted = await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        assert submitted.status_code == 200
        approved = await client.post(
            f"/api/v1/admin/bot-apps/{app['id']}/review",
            headers=reviewer,
            json={"decision": "approve"},
        )
        assert approved.status_code == 200

        server = await create_server(client, admin, "权限安装服")
        installed = await client.post(
            f"/api/v1/apps/{app['id']}/install/{server['id']}",
            headers=admin,
            json={"permissions": ["SEND_MESSAGES", "VIEW_CHANNEL"]},
        )
        assert installed.status_code == 200, installed.text
        assert installed.json()["permissions"] == ["SEND_MESSAGES", "VIEW_CHANNEL"]

        denied = await client.post(
            f"/api/v1/apps/{app['id']}/install/{server['id']}",
            headers=admin,
            json={"permissions": ["MANAGE_SERVER"]},
        )
        assert denied.status_code == 400

        found = await client.get("/api/v1/apps?q=搜索测试", headers=admin)
        assert [item["id"] for item in found.json()] == [app["id"]]
        empty = await client.get("/api/v1/apps?q=不存在的应用", headers=admin)
        assert empty.json() == []
        by_category = await client.get("/api/v1/apps?category=game", headers=admin)
        assert all(item["category"] == "game" for item in by_category.json())
    finally:
        settings.platform_admin_emails = original_admins
