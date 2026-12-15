from httpx import AsyncClient

from app.config import settings
from tests.conftest import register


async def test_template_report_and_takedown(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]

    template = (
        await client.post(
            f"/api/v1/servers/{server_id}/template",
            headers=alice,
            json={"name": "可举报模板"},
        )
    ).json()
    code = template["code"]

    reported = await client.post(
        f"/api/v1/templates/{code}/report",
        headers=bob,
        json={"reason": "spam", "detail": "目录里重复刷屏"},
    )
    assert reported.status_code == 201, reported.text
    report_id = reported.json()["id"]
    merged = await client.post(
        f"/api/v1/templates/{code}/report",
        headers=bob,
        json={"reason": "spam", "detail": "再次举报"},
    )
    assert merged.json() == {"id": report_id, "merged": True}

    original_admins = settings.platform_admin_emails
    settings.platform_admin_emails = "template-admin@example.com"
    try:
        admin_tokens = await register(client, "template-admin@example.com")
        admin = {"Authorization": f"Bearer {admin_tokens['access_token']}"}

        denied = await client.get("/api/v1/admin/template-reports", headers=bob)
        assert denied.status_code == 403

        listed = await client.get("/api/v1/admin/template-reports", headers=admin)
        assert listed.status_code == 200, listed.text
        assert [row["id"] for row in listed.json()] == [report_id]

        resolved = await client.post(
            f"/api/v1/admin/template-reports/{report_id}/resolve",
            headers=admin,
            json={"action": "takedown", "note": "确认违规"},
        )
        assert resolved.status_code == 200, resolved.text
        assert resolved.json()["template_taken_down"] is True

        public = await client.get(f"/api/v1/templates/{code}")
        assert public.status_code == 404
        directory = await client.get("/api/v1/templates")
        assert code not in [row["code"] for row in directory.json()]
        blocked = await client.post(
            "/api/v1/servers",
            headers=alice,
            json={"name": "下架模板实例", "template_code": code},
        )
        assert blocked.status_code == 404

        restored = await client.patch(
            f"/api/v1/admin/templates/{template['id']}/visibility",
            headers=admin,
            json={"taken_down": False},
        )
        assert restored.status_code == 200, restored.text
        assert (await client.get(f"/api/v1/templates/{code}")).status_code == 200
    finally:
        settings.platform_admin_emails = original_admins
