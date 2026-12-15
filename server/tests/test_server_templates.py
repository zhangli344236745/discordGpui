from httpx import AsyncClient

from tests.conftest import add_member


async def test_server_template_lifecycle(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    denied = await client.post(
        f"/api/v1/servers/{server_id}/template",
        headers=bob,
        json={"name": "越权"},
    )
    assert denied.status_code == 403

    created = await client.post(
        f"/api/v1/servers/{server_id}/template",
        headers=alice,
        json={"name": "开黑模板", "description": "分类与频道结构"},
    )
    assert created.status_code == 201, created.text
    template = created.json()
    assert template["name"] == "开黑模板"
    assert template["categories"] >= 2
    assert template["channels"] >= 2
    assert template["usage_count"] == 0
    code = template["code"]

    listed = await client.get(f"/api/v1/servers/{server_id}/templates", headers=alice)
    assert [row["id"] for row in listed.json()] == [template["id"]]

    public = await client.get(f"/api/v1/templates/{code}")
    assert public.status_code == 200, public.text
    assert public.json()["description"] == "分类与频道结构"
    preview = public.json()["preview"]
    assert len(preview) >= 2
    preview_names = {category["name"] for category in preview}
    assert "文字频道" in preview_names
    preview_channels = {
        channel["name"]
        for category in preview
        for channel in category["channels"]
    }
    assert {"一般", "大厅"} <= preview_channels

    made = await client.post(
        "/api/v1/servers",
        headers=alice,
        json={"name": "模板复制", "template_code": code},
    )
    assert made.status_code == 201, made.text
    new_id = made.json()["id"]
    tree = await client.get(f"/api/v1/servers/{new_id}/channels", headers=alice)
    names = {channel["name"] for channel in tree.json()["channels"]}
    assert {"一般", "大厅"} <= names

    refreshed = await client.get(f"/api/v1/templates/{code}")
    assert refreshed.json()["usage_count"] == 1

    missing = await client.post(
        "/api/v1/servers",
        headers=alice,
        json={"name": "坏模板", "template_code": "missing999"},
    )
    assert missing.status_code == 404

    removed = await client.delete(
        f"/api/v1/servers/{server_id}/templates/{template['id']}", headers=alice
    )
    assert removed.status_code == 204
    gone = await client.get(f"/api/v1/templates/{code}")
    assert gone.status_code == 404
    after = await client.post(
        "/api/v1/servers",
        headers=alice,
        json={"name": "删除后", "template_code": code},
    )
    assert after.status_code == 404
