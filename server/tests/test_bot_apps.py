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


async def test_bot_install_permissions_enforced_at_runtime(client: AsyncClient) -> None:
    from app.db import SessionLocal
    from app.models import BotToken
    from tests.conftest import first_channel

    owner = await auth_headers(client, "app-runtime-owner@example.com")
    reviewer = await auth_headers(client, "app-runtime-reviewer@example.com")
    admin = await auth_headers(client, "app-runtime-admin@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-runtime-reviewer@example.com"

    async def publish(name: str, permissions: list[str]) -> dict:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": name,
                "description": "用于验证安装权限运行时校验的示例机器人应用",
                "category": "utility",
                "permissions": permissions,
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert (
            await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        ).status_code == 200
        approved = await client.post(
            f"/api/v1/admin/bot-apps/{app['id']}/review",
            headers=reviewer,
            json={"decision": "approve"},
        )
        assert approved.status_code == 200, approved.text
        return app

    async def install(app: dict, server_id: str, permissions: list[str] | None = None) -> str:
        body = {} if permissions is None else {"permissions": permissions}
        result = await client.post(
            f"/api/v1/apps/{app['id']}/install/{server_id}", headers=admin, json=body
        )
        assert result.status_code == 200, result.text
        rotated = await client.post(
            f"/api/v1/apps/{app['id']}/installations/{server_id}/token", headers=owner
        )
        assert rotated.status_code == 200, rotated.text
        return rotated.json()["token"]

    try:
        server = await create_server(client, admin, "运行时权限服")
        channel = await first_channel(client, admin, server["id"])

        sender = await publish("发送机器人", ["SEND_MESSAGES"])
        token = await install(sender, server["id"], ["SEND_MESSAGES"])
        ok = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers={"Authorization": f"Bot {token}"},
            json={"content": "有发送权限"},
        )
        assert ok.status_code == 201, ok.text

        attachment_denied = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers={"Authorization": f"Bot {token}"},
            json={"content": "带附件", "attachment_ids": ["missing"]},
        )
        assert attachment_denied.status_code == 403
        assert "ATTACH_FILES" in attachment_denied.json()["error"]["message"]

        viewer = await publish("只读机器人", ["VIEW_CHANNEL"])
        viewer_token = await install(viewer, server["id"])
        denied = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers={"Authorization": f"Bot {viewer_token}"},
            json={"content": "没有发送权限"},
        )
        assert denied.status_code == 403
        assert "SEND_MESSAGES" in denied.json()["error"]["message"]

        other = await create_server(client, admin, "另一台服")
        other_channel = await first_channel(client, admin, other["id"])
        cross = await client.post(
            f"/api/v1/channels/{other_channel['id']}/messages",
            headers={"Authorization": f"Bot {token}"},
            json={"content": "跨服"},
        )
        assert cross.status_code == 404

        # 旧安装令牌 permissions=NULL：沿用历史行为，不做安装级限制
        async with SessionLocal() as db:
            from sqlalchemy import select

            row = await db.scalar(
                select(BotToken).where(
                    BotToken.app_id == sender["id"], BotToken.revoked.is_(False)
                )
            )
            row.permissions = None
            await db.commit()
        legacy = await client.post(
            f"/api/v1/channels/{channel['id']}/messages",
            headers={"Authorization": f"Bot {token}"},
            json={"content": "旧令牌"},
        )
        assert legacy.status_code == 201, legacy.text
    finally:
        settings.platform_admin_emails = original_admins


async def test_bot_app_analytics(client: AsyncClient) -> None:
    from tests.conftest import first_channel

    owner = await auth_headers(client, "app-analytics-owner@example.com")
    reviewer = await auth_headers(client, "app-analytics-reviewer@example.com")
    admin = await auth_headers(client, "app-analytics-admin@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-analytics-reviewer@example.com"
    try:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": "分析机器人",
                "description": "用于验证应用安装与使用分析接口的示例机器人应用",
                "category": "utility",
                "permissions": ["SEND_MESSAGES"],
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert (
            await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        ).status_code == 200
        assert (
            await client.post(
                f"/api/v1/admin/bot-apps/{app['id']}/review",
                headers=reviewer,
                json={"decision": "approve"},
            )
        ).status_code == 200

        for name in ("分析服一", "分析服二"):
            server = await create_server(client, admin, name)
            channel = await first_channel(client, admin, server["id"])
            installed = await client.post(
                f"/api/v1/apps/{app['id']}/install/{server['id']}", headers=admin
            )
            assert installed.status_code == 200, installed.text
            rotated = await client.post(
                f"/api/v1/apps/{app['id']}/installations/{server['id']}/token",
                headers=owner,
            )
            assert rotated.status_code == 200, rotated.text
            sent = await client.post(
                f"/api/v1/channels/{channel['id']}/messages",
                headers={"Authorization": f"Bot {rotated.json()['token']}"},
                json={"content": f"{name} 的机器人消息"},
            )
            assert sent.status_code == 201, sent.text

        analytics = await client.get(
            f"/api/v1/apps/{app['id']}/analytics?days=7", headers=owner
        )
        assert analytics.status_code == 200, analytics.text
        data = analytics.json()
        assert data["days"] == 7
        assert data["total_installations"] == 2
        assert data["active_installations"] == 2
        assert data["new_installations"] == 2
        assert data["total_messages"] == 2
        assert data["active_servers"] == 2
        assert sum(day["messages"] for day in data["daily"]) == 2
        assert len(data["daily"]) == 7
        assert {row["server_name"] for row in data["servers"]} == {"分析服一", "分析服二"}

        month = await client.get(
            f"/api/v1/apps/{app['id']}/analytics?days=30", headers=owner
        )
        assert month.status_code == 200
        assert len(month.json()["daily"]) == 30

        denied = await client.get(
            f"/api/v1/apps/{app['id']}/analytics", headers=admin
        )
        assert denied.status_code == 404
        bad = await client.get(
            f"/api/v1/apps/{app['id']}/analytics?days=0", headers=owner
        )
        assert bad.status_code == 422
    finally:
        settings.platform_admin_emails = original_admins


async def test_bot_app_ratings(client: AsyncClient) -> None:

    from app.db import SessionLocal
    from app.models import ServerMember

    owner = await auth_headers(client, "app-rating-owner@example.com")
    reviewer = await auth_headers(client, "app-rating-reviewer@example.com")
    admin = await auth_headers(client, "app-rating-admin@example.com")
    second = await auth_headers(client, "app-rating-second@example.com")
    outsider = await auth_headers(client, "app-rating-outsider@example.com")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "app-rating-reviewer@example.com"
    try:
        created = await client.post(
            "/api/v1/apps",
            headers=owner,
            json={
                "name": "评分机器人",
                "description": "用于验证应用评分、平均分与评价列表的示例应用",
                "category": "utility",
                "permissions": ["SEND_MESSAGES"],
            },
        )
        assert created.status_code == 201, created.text
        app = created.json()
        assert (
            await client.post(f"/api/v1/apps/{app['id']}/submit", headers=owner)
        ).status_code == 200
        assert (
            await client.post(
                f"/api/v1/admin/bot-apps/{app['id']}/review",
                headers=reviewer,
                json={"decision": "approve"},
            )
        ).status_code == 200
        server = await create_server(client, admin, "评分安装服")
        assert (
            await client.post(
                f"/api/v1/apps/{app['id']}/install/{server['id']}", headers=admin
            )
        ).status_code == 200

        rated = await client.put(
            f"/api/v1/apps/{app['id']}/rating",
            headers=admin,
            json={"rating": 5, "comment": "很好用"},
        )
        assert rated.status_code == 200, rated.text
        assert rated.json()["average"] == 5.0
        assert rated.json()["count"] == 1

        listed = await client.get(
            f"/api/v1/apps/{app['id']}/ratings", headers=admin
        )
        assert listed.status_code == 200, listed.text
        assert listed.json()["my_rating"] == 5
        assert listed.json()["items"][0]["comment"] == "很好用"

        updated = await client.put(
            f"/api/v1/apps/{app['id']}/rating",
            headers=admin,
            json={"rating": 3},
        )
        assert updated.status_code == 200
        assert updated.json()["count"] == 1
        assert updated.json()["average"] == 3.0

        second_me = (await client.get("/api/v1/users/@me", headers=second)).json()
        async with SessionLocal() as db:
            if await db.get(ServerMember, (server["id"], second_me["id"])) is None:
                db.add(
                    ServerMember(
                        server_id=server["id"], user_id=second_me["id"], nickname=""
                    )
                )
                await db.commit()
        second_rating = await client.put(
            f"/api/v1/apps/{app['id']}/rating",
            headers=second,
            json={"rating": 4, "comment": ""},
        )
        assert second_rating.status_code == 200
        assert second_rating.json()["count"] == 2
        assert second_rating.json()["average"] == 3.5
        assert second_rating.json()["distribution"] == [0, 0, 1, 1, 0]

        denied = await client.put(
            f"/api/v1/apps/{app['id']}/rating",
            headers=outsider,
            json={"rating": 5},
        )
        assert denied.status_code == 403

        directory = await client.get("/api/v1/apps", headers=admin)
        row = next(item for item in directory.json() if item["id"] == app["id"])
        assert row["rating_count"] == 2
        assert row["rating_average"] == 3.5

        mine = await client.get("/api/v1/apps/mine", headers=owner)
        row = next(item for item in mine.json() if item["id"] == app["id"])
        assert row["rating_count"] == 2

        removed = await client.delete(
            f"/api/v1/apps/{app['id']}/rating", headers=admin
        )
        assert removed.status_code == 204
        after = await client.get(
            f"/api/v1/apps/{app['id']}/ratings", headers=admin
        )
        assert after.json()["count"] == 1
        assert after.json()["my_rating"] is None

        bad = await client.put(
            f"/api/v1/apps/{app['id']}/rating",
            headers=admin,
            json={"rating": 6},
        )
        assert bad.status_code == 422
    finally:
        settings.platform_admin_emails = original_admins
