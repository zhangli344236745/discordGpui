from httpx import AsyncClient

from tests.conftest import add_member, create_server, me, register


async def test_appeal_flow(client: AsyncClient) -> None:
    owner_tokens = await register(client, "appeal-owner@example.com")
    owner = {"Authorization": f"Bearer {owner_tokens['access_token']}"}
    member_tokens = await register(client, "appeal-member@example.com")
    member = {"Authorization": f"Bearer {member_tokens['access_token']}"}
    member_me = await me(client, member)
    server = await create_server(client, owner, "申诉服")
    await add_member(server["id"], member_me["id"])
    banned = await client.post(
        f"/api/v1/servers/{server['id']}/bans",
        headers=owner,
        json={"user_id": member_me["id"], "reason": "测试"},
    )
    assert banned.status_code == 201, banned.text

    created = await client.post(
        f"/api/v1/servers/{server['id']}/appeals",
        headers=member,
        json={"reason": "这是一次误封，请管理员复核"},
    )
    assert created.status_code == 201, created.text
    appeal_id = created.json()["id"]
    duplicate = await client.post(
        f"/api/v1/servers/{server['id']}/appeals",
        headers=member,
        json={"reason": "这是一次误封，请管理员复核"},
    )
    assert duplicate.status_code == 201
    assert duplicate.json()["id"] == appeal_id

    denied = await client.get(f"/api/v1/servers/{server['id']}/appeals", headers=member)
    assert denied.status_code == 404
    listed = await client.get(f"/api/v1/servers/{server['id']}/appeals", headers=owner)
    assert listed.status_code == 200, listed.text
    assert listed.json()["items"][0]["name"] == member_me["display_name"]

    approved = await client.patch(
        f"/api/v1/servers/{server['id']}/appeals/{appeal_id}",
        headers=owner,
        json={"status": "approved", "note": "已核实"},
    )
    assert approved.status_code == 200, approved.text
    assert approved.json()["status"] == "approved"
    join = await client.post(
        f"/api/v1/discover/servers/{server['id']}/join", headers=member
    )
    assert join.status_code == 200, join.text
