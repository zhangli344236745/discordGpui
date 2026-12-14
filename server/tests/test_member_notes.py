from httpx import AsyncClient

from tests.conftest import add_member


async def test_member_notes_permissions_and_crud(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)

    denied = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes", headers=bob
    )
    assert denied.status_code == 403

    empty = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes", headers=alice
    )
    assert empty.status_code == 200, empty.text
    assert empty.json() == []

    created = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "  多次刷屏，已口头提醒  "},
    )
    assert created.status_code == 201, created.text
    note = created.json()
    assert note["content"] == "多次刷屏，已口头提醒"
    assert note["author"]["name"] == "alice_u"
    assert note["can_delete"] is True

    listed = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes", headers=alice
    )
    assert [row["id"] for row in listed.json()] == [note["id"]]

    blank = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "   "},
    )
    assert blank.status_code == 400

    too_long = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "x" * 501},
    )
    assert too_long.status_code == 422

    missing = await client.post(
        f"/api/v1/servers/{server_id}/members/missing/notes",
        headers=alice,
        json={"content": "不该存在"},
    )
    assert missing.status_code == 404

    bob_delete = await client.delete(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes/{note['id']}",
        headers=bob,
    )
    assert bob_delete.status_code == 403

    deleted = await client.delete(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes/{note['id']}",
        headers=alice,
    )
    assert deleted.status_code == 204
    listed = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes", headers=alice
    )
    assert listed.json() == []


async def test_member_notes_csv_export(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)

    created = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": '带,逗号\n换行 "引号"'},
    )
    assert created.status_code == 201, created.text

    denied = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes/export", headers=bob
    )
    assert denied.status_code == 403

    exported = await client.get(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes/export", headers=alice
    )
    assert exported.status_code == 200, exported.text
    assert exported.headers["content-type"].startswith("text/csv")
    assert "member-notes-" in exported.headers["content-disposition"]
    body = exported.text
    assert body.startswith("created_at,author,content\r\n")
    assert '"带,逗号\n换行 ""引号"""' in body, body
