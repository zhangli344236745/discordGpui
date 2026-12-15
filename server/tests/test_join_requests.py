from httpx import AsyncClient

from tests.conftest import add_member, register


async def test_join_approval_flow(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]

    patched = await client.patch(
        f"/api/v1/servers/{server_id}",
        headers=alice,
        json={"join_approval": True},
    )
    assert patched.status_code == 200, patched.text
    assert patched.json()["join_approval"] is True

    carol_tokens = await register(client, "carol-join@example.com")
    carol = {"Authorization": f"Bearer {carol_tokens['access_token']}"}
    carol_id = (await client.get("/api/v1/users/@me", headers=carol)).json()["id"]

    joined = await client.post(f"/api/v1/discover/servers/{server_id}/join", headers=carol)
    assert joined.status_code == 200, joined.text
    assert joined.json()["pending"] is True
    request_id = joined.json()["request_id"]

    again = await client.post(f"/api/v1/discover/servers/{server_id}/join", headers=carol)
    assert again.json() == {"pending": True, "request_id": request_id}

    servers = (await client.get("/api/v1/servers", headers=carol)).json()
    assert servers == []

    listed = await client.get(f"/api/v1/servers/{server_id}/join-requests", headers=alice)
    assert listed.status_code == 200, listed.text
    assert [row["id"] for row in listed.json()] == [request_id]
    assert listed.json()[0]["user"]["id"] == carol_id

    approved = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{request_id}/approve",
        headers=alice,
    )
    assert approved.status_code == 200, approved.text
    assert approved.json()["status"] == "approved"

    servers = (await client.get("/api/v1/servers", headers=carol)).json()
    assert any(server["id"] == server_id for server in servers)
    pending = await client.get(
        f"/api/v1/servers/{server_id}/join-requests", headers=alice
    )
    assert pending.json() == []

    dave_tokens = await register(client, "dave-join@example.com")
    dave = {"Authorization": f"Bearer {dave_tokens['access_token']}"}
    rejected = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=dave
    )
    reject_id = rejected.json()["request_id"]
    done = await client.post(
        f"/api/v1/servers/{server_id}/join-requests/{reject_id}/reject",
        headers=alice,
    )
    assert done.json()["status"] == "rejected"
    assert (await client.get("/api/v1/servers", headers=dave)).json() == []

    reapply = await client.post(
        f"/api/v1/discover/servers/{server_id}/join", headers=dave
    )
    assert reapply.json() == {"pending": True, "request_id": reject_id}

    # 普通成员不能审批
    bob_id = world["bob_user"]["id"]
    await add_member(server_id, bob_id)
    forbidden = await client.get(
        f"/api/v1/servers/{server_id}/join-requests", headers=world["bob"]
    )
    assert forbidden.status_code == 403
