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


async def test_member_notes_author_and_time_filters(
    client: AsyncClient, world: dict
) -> None:
    from datetime import timedelta

    from app.db import SessionLocal, utcnow
    from app.models import MemberNote

    alice = world["alice"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    alice_id = world["alice_user"]["id"]
    await add_member(server_id, bob_id)

    created = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "十天前的观察"},
    )
    assert created.status_code == 201, created.text
    note_id = created.json()["id"]

    async with SessionLocal() as db:
        note = await db.get(MemberNote, note_id)
        note.created_at = utcnow() - timedelta(days=10)
        await db.commit()

    base = f"/api/v1/servers/{server_id}/members/{bob_id}/notes"
    recent = await client.get(f"{base}?days=1", headers=alice)
    assert recent.status_code == 200, recent.text
    assert recent.json() == []

    month = await client.get(f"{base}?days=30", headers=alice)
    assert [row["id"] for row in month.json()] == [note_id]

    by_author = await client.get(f"{base}?author_id={alice_id}", headers=alice)
    assert [row["id"] for row in by_author.json()] == [note_id]
    by_other = await client.get(f"{base}?author_id={bob_id}", headers=alice)
    assert by_other.json() == []

    invalid = await client.get(f"{base}?days=0", headers=alice)
    assert invalid.status_code == 422

    export_recent = await client.get(f"{base}/export?days=1", headers=alice)
    assert export_recent.text == "created_at,author,content\r\n"
    export_month = await client.get(f"{base}/export?days=30", headers=alice)
    assert "十天前的观察" in export_month.text


async def test_server_member_notes_batch_export(
    client: AsyncClient, world: dict
) -> None:
    from datetime import timedelta

    from app.db import SessionLocal, utcnow
    from app.models import MemberNote

    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)

    first = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "近期观察"},
    )
    second = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": '旧备注,含"引号"'},
    )
    async with SessionLocal() as db:
        row = await db.get(MemberNote, second.json()["id"])
        row.created_at = utcnow() - timedelta(days=20)
        await db.commit()

    denied = await client.get(f"/api/v1/servers/{server_id}/member-notes", headers=bob)
    assert denied.status_code == 403

    listed = await client.get(f"/api/v1/servers/{server_id}/member-notes", headers=alice)
    assert listed.status_code == 200, listed.text
    assert [row["id"] for row in listed.json()] == [
        first.json()["id"],
        second.json()["id"],
    ]
    assert listed.json()[0]["target"]["name"] == "bob_u"
    assert listed.json()[0]["author"]["name"] == "alice_u"

    recent = await client.get(
        f"/api/v1/servers/{server_id}/member-notes?days=7", headers=alice
    )
    assert [row["id"] for row in recent.json()] == [first.json()["id"]]

    exported = await client.get(
        f"/api/v1/servers/{server_id}/member-notes/export", headers=alice
    )
    assert exported.status_code == 200, exported.text
    assert exported.text.startswith("target_id,target_name,created_at,author,content\r\n")
    assert '"旧备注,含""引号"""' in exported.text
    assert "近期观察" in exported.text


async def test_prune_old_member_notes(client: AsyncClient, world: dict) -> None:
    from datetime import timedelta

    from app.db import SessionLocal, utcnow
    from app.models import MemberNote

    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)

    old = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "很久以前"},
    )
    recent = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "最近"},
    )
    async with SessionLocal() as db:
        row = await db.get(MemberNote, old.json()["id"])
        row.created_at = utcnow() - timedelta(days=40)
        await db.commit()
    archived = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes/{old.json()['id']}/archive",
        headers=alice,
    )
    assert archived.status_code == 200, archived.text
    assert archived.json()["archived"] is True

    denied = await client.post(
        f"/api/v1/servers/{server_id}/member-notes/prune",
        headers=bob,
        json={"days": 30},
    )
    assert denied.status_code == 403

    invalid = await client.post(
        f"/api/v1/servers/{server_id}/member-notes/prune",
        headers=alice,
        json={"days": 0},
    )
    assert invalid.status_code == 422

    pruned = await client.post(
        f"/api/v1/servers/{server_id}/member-notes/prune",
        headers=alice,
        json={"days": 30},
    )
    assert pruned.status_code == 200, pruned.text
    assert pruned.json()["deleted"] == 1
    remaining = await client.get(
        f"/api/v1/servers/{server_id}/member-notes", headers=alice
    )
    assert [row["id"] for row in remaining.json()] == [recent.json()["id"]]



async def test_member_notes_archive_and_restore(
    client: AsyncClient, world: dict
) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)

    first = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "已处理，保留备查"},
    )
    second = await client.post(
        f"/api/v1/servers/{server_id}/members/{bob_id}/notes",
        headers=alice,
        json={"content": "仍在观察"},
    )
    assert first.status_code == 201, first.text
    assert second.status_code == 201, second.text
    first_id = first.json()["id"]
    second_id = second.json()["id"]
    assert first.json()["archived"] is False

    base = f"/api/v1/servers/{server_id}/members/{bob_id}/notes"
    server_base = f"/api/v1/servers/{server_id}/member-notes"
    archive_url = f"{base}/{first_id}/archive"
    restore_url = f"{base}/{first_id}/restore"

    bob_archive = await client.post(archive_url, headers=bob)
    assert bob_archive.status_code == 403
    bob_restore = await client.post(restore_url, headers=bob)
    assert bob_restore.status_code == 403
    missing = await client.post(
        f"{base}/missing-note/archive", headers=alice
    )
    assert missing.status_code == 404

    archived = await client.post(archive_url, headers=alice)
    assert archived.status_code == 200, archived.text
    assert archived.json() == {"id": first_id, "archived": True}
    again = await client.post(archive_url, headers=alice)
    assert again.status_code == 200
    assert again.json() == {"id": first_id, "archived": True}

    active = await client.get(base, headers=alice)
    assert active.status_code == 200, active.text
    assert [row["id"] for row in active.json()] == [second_id]
    assert active.json()[0]["archived"] is False

    only_archived = await client.get(f"{base}?archived=archived", headers=alice)
    assert [row["id"] for row in only_archived.json()] == [first_id]
    assert only_archived.json()[0]["archived"] is True

    all_notes = await client.get(f"{base}?archived=all", headers=alice)
    assert [row["id"] for row in all_notes.json()] == [second_id, first_id]
    invalid = await client.get(f"{base}?archived=bad", headers=alice)
    assert invalid.status_code == 422

    server_active = await client.get(server_base, headers=alice)
    assert [row["id"] for row in server_active.json()] == [second_id]
    server_archived = await client.get(f"{server_base}?archived=archived", headers=alice)
    assert [row["id"] for row in server_archived.json()] == [first_id]
    assert server_archived.json()[0]["archived"] is True

    export_active = await client.get(f"{base}/export", headers=alice)
    assert "仍在观察" in export_active.text
    assert "已处理，保留备查" not in export_active.text
    export_archived = await client.get(f"{base}/export?archived=archived", headers=alice)
    assert "已处理，保留备查" in export_archived.text
    assert "仍在观察" not in export_archived.text
    server_export_archived = await client.get(
        f"{server_base}/export?archived=archived", headers=alice
    )
    assert "已处理，保留备查" in server_export_archived.text
    assert "仍在观察" not in server_export_archived.text

    restored = await client.post(restore_url, headers=alice)
    assert restored.status_code == 200, restored.text
    assert restored.json() == {"id": first_id, "archived": False}
    again_restore = await client.post(restore_url, headers=alice)
    assert again_restore.json() == {"id": first_id, "archived": False}
    active = await client.get(base, headers=alice)
    assert [row["id"] for row in active.json()] == [second_id, first_id]
    only_archived = await client.get(f"{base}?archived=archived", headers=alice)
    assert only_archived.json() == []
