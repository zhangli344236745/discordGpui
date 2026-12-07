from httpx import AsyncClient

from app.config import settings
from tests.conftest import auth_headers, create_server


async def test_server_discovery_review_flow(client: AsyncClient) -> None:
    owner = await auth_headers(client, "discover-owner@example.com")
    reviewer = await auth_headers(client, "discover-reviewer@example.com")
    other = await auth_headers(client, "discover-other@example.com")
    server = await create_server(client, owner, "发现审核服")

    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "discover-reviewer@example.com"
    try:
        listed = await client.get("/api/v1/discover/servers", headers=other)
        assert server["id"] not in [row["id"] for row in listed.json()]

        short = await client.post(
            f"/api/v1/servers/{server['id']}/discover/submit", headers=owner
        )
        assert short.status_code == 400

        patched = await client.patch(
            f"/api/v1/servers/{server['id']}",
            headers=owner,
            json={"description": "这是一个用于发现页审核测试的公开服务器，描述足够长。"},
        )
        assert patched.status_code == 200, patched.text
        submitted = await client.post(
            f"/api/v1/servers/{server['id']}/discover/submit", headers=owner
        )
        assert submitted.status_code == 200, submitted.text
        assert submitted.json()["discovery_status"] == "pending"

        listed = await client.get("/api/v1/discover/servers", headers=other)
        assert server["id"] not in [row["id"] for row in listed.json()]

        queue = await client.get("/api/v1/discover/admin/servers", headers=reviewer)
        assert queue.status_code == 200, queue.text
        assert server["id"] in [row["id"] for row in queue.json()]
        denied = await client.get("/api/v1/discover/admin/servers", headers=owner)
        assert denied.status_code == 403

        approved = await client.post(
            f"/api/v1/discover/admin/servers/{server['id']}/review",
            headers=reviewer,
            json={"decision": "approve"},
        )
        assert approved.status_code == 200, approved.text
        assert approved.json()["discovery_status"] == "approved"

        listed = await client.get("/api/v1/discover/servers", headers=other)
        assert server["id"] in [row["id"] for row in listed.json()]
        joined = await client.post(
            f"/api/v1/discover/servers/{server['id']}/join", headers=other
        )
        assert joined.status_code == 200, joined.text

        withdrawn = await client.post(
            f"/api/v1/servers/{server['id']}/discover/withdraw", headers=owner
        )
        assert withdrawn.status_code == 200
        listed = await client.get("/api/v1/discover/servers", headers=other)
        assert server["id"] not in [row["id"] for row in listed.json()]
    finally:
        settings.platform_admin_emails = original_admins


async def test_server_discovery_rejection(client: AsyncClient) -> None:
    owner = await auth_headers(client, "discover-reject-owner@example.com")
    reviewer = await auth_headers(client, "discover-reject-reviewer@example.com")
    server = await create_server(client, owner, "被拒服务器")
    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "discover-reject-reviewer@example.com"
    try:
        await client.patch(
            f"/api/v1/servers/{server['id']}",
            headers=owner,
            json={"description": "这是一个会被拒绝的公开服务器，用于验证审核意见返回。"},
        )
        assert (
            await client.post(
                f"/api/v1/servers/{server['id']}/discover/submit", headers=owner
            )
        ).status_code == 200

        no_note = await client.post(
            f"/api/v1/discover/admin/servers/{server['id']}/review",
            headers=reviewer,
            json={"decision": "reject"},
        )
        assert no_note.status_code == 400

        rejected = await client.post(
            f"/api/v1/discover/admin/servers/{server['id']}/review",
            headers=reviewer,
            json={"decision": "reject", "note": "简介需要补充社区规则"},
        )
        assert rejected.status_code == 200, rejected.text
        assert rejected.json()["discovery_status"] == "rejected"
        assert rejected.json()["discovery_note"] == "简介需要补充社区规则"
        resubmit = await client.post(
            f"/api/v1/servers/{server['id']}/discover/submit", headers=owner
        )
        assert resubmit.status_code == 200
        assert resubmit.json()["discovery_status"] == "pending"
    finally:
        settings.platform_admin_emails = original_admins


async def test_discovery_server_detail_preview(client: AsyncClient) -> None:
    owner = await auth_headers(client, "preview-owner@example.com")
    viewer = await auth_headers(client, "preview-viewer@example.com")
    server = await create_server(client, owner, "预览服务器")
    from app.db import SessionLocal
    from app.models import Server as ServerModel

    async with SessionLocal() as db:
        row = await db.get(ServerModel, server["id"])
        row.discovery_status = "approved"
        row.is_public = True
        row.description = "用于加入前预览的服务器简介，包含频道与规则信息。"
        await db.commit()

    from tests.conftest import create_channel

    channel = await create_channel(client, owner, server["id"], "预览频道", "text")
    detail = await client.get(
        f"/api/v1/discover/servers/{server['id']}", headers=viewer
    )
    assert detail.status_code == 200, detail.text
    data = detail.json()
    assert data["name"] == "预览服务器"
    assert data["joined"] is False
    assert data["owner_name"]
    channel_names = [
        item["name"]
        for category in data["categories"]
        for item in category["channels"]
    ] + [item["name"] for item in data["uncategorized"]]
    assert channel["name"] in channel_names

    message = await client.post(
        f"/api/v1/channels/{channel['id']}/messages",
        headers=owner,
        json={"content": "欢迎来到试读频道"},
    )
    assert message.status_code == 201, message.text
    preview = await client.put(
        f"/api/v1/servers/{server['id']}/discover/preview-channel",
        headers=owner,
        json={"channel_id": channel["id"]},
    )
    assert preview.status_code == 200, preview.text
    assert preview.json()["preview_channel_id"] == channel["id"]

    previewed = await client.get(
        f"/api/v1/discover/servers/{server['id']}", headers=viewer
    )
    assert previewed.status_code == 200
    preview_data = previewed.json()
    assert preview_data["preview_channel"]["id"] == channel["id"]
    assert any(
        row["content"] == "欢迎来到试读频道"
        for row in preview_data["preview_messages"]
    )
    assert any(row["name"] for row in preview_data["members"])

    invalid = await client.put(
        f"/api/v1/servers/{server['id']}/discover/preview-channel",
        headers=owner,
        json={"channel_id": "not-a-channel"},
    )
    assert invalid.status_code == 400

    cleared = await client.put(
        f"/api/v1/servers/{server['id']}/discover/preview-channel",
        headers=owner,
        json={"channel_id": None},
    )
    assert cleared.status_code == 200
    cleared_detail = await client.get(
        f"/api/v1/discover/servers/{server['id']}", headers=viewer
    )
    assert cleared_detail.json()["preview_channel"] is None
    assert cleared_detail.json()["preview_messages"] == []

    joined = await client.post(
        f"/api/v1/discover/servers/{server['id']}/join", headers=viewer
    )
    assert joined.status_code == 200, joined.text
    after = await client.get(
        f"/api/v1/discover/servers/{server['id']}", headers=viewer
    )
    assert after.json()["joined"] is True

    hidden = await create_server(client, owner, "未审核服务器")
    denied = await client.get(
        f"/api/v1/discover/servers/{hidden['id']}", headers=viewer
    )
    assert denied.status_code == 404
