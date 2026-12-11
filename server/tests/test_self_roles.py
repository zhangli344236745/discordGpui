from httpx import AsyncClient

from tests.conftest import add_member


async def test_self_roles_toggle(client: AsyncClient, world: dict) -> None:
    alice, bob = world["alice"], world["bob"]
    server_id = world["server"]["id"]
    await add_member(server_id, world["bob_user"]["id"])

    role = await client.post(
        f"/api/v1/servers/{server_id}/roles",
        headers=alice,
        json={"name": "自选", "color": 0x00A8FC},
    )
    assert role.status_code == 201, role.text
    role_id = role.json()["id"]

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"self_role_ids": [role_id]},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["self_role_ids"] == [role_id]

    listed = await client.get(
        f"/api/v1/servers/{server_id}/self-roles", headers=bob
    )
    assert listed.status_code == 200, listed.text
    assert listed.json() == [
        {"id": role_id, "name": "自选", "color": 0x00A8FC, "assigned": False}
    ]

    assigned = await client.put(
        f"/api/v1/servers/{server_id}/self-roles/{role_id}",
        headers=bob,
        json={"assigned": True},
    )
    assert assigned.status_code == 200, assigned.text
    listed = await client.get(
        f"/api/v1/servers/{server_id}/self-roles", headers=bob
    )
    assert listed.json()[0]["assigned"] is True

    audit = (
        await client.get(f"/api/v1/servers/{server_id}/audit", headers=alice)
    ).json()
    items = audit["items"] if isinstance(audit, dict) else audit
    entry = next(item for item in items if "领取了自我角色" in item["detail"])
    assert entry["target"] == role_id

    removed = await client.put(
        f"/api/v1/servers/{server_id}/self-roles/{role_id}",
        headers=bob,
        json={"assigned": False},
    )
    assert removed.status_code == 200, removed.text
    listed = await client.get(
        f"/api/v1/servers/{server_id}/self-roles", headers=bob
    )
    assert listed.json()[0]["assigned"] is False

    audit = (
        await client.get(f"/api/v1/servers/{server_id}/audit", headers=alice)
    ).json()
    items = audit["items"] if isinstance(audit, dict) else audit
    entry = next(item for item in items if "取消了自我角色" in item["detail"])
    assert entry["target"] == role_id

    invalid = await client.put(
        f"/api/v1/servers/{server_id}/self-roles/missing",
        headers=bob,
        json={"assigned": True},
    )
    assert invalid.status_code == 404
