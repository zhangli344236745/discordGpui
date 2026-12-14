from httpx import AsyncClient

from tests.conftest import create_server


async def test_server_folder_lifecycle(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]

    listed = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    assert listed.status_code == 200, listed.text
    assert listed.json() == {"folders": []}

    created = await client.post(
        "/api/v1/users/@me/server-folders", headers=alice, json={"name": "游戏"}
    )
    assert created.status_code == 201, created.text
    folder = created.json()
    assert folder["name"] == "游戏"
    assert folder["color"] == 0x5865F2
    assert folder["collapsed"] is False
    assert folder["position"] == 0
    assert folder["server_ids"] == []

    duplicate = await client.post(
        "/api/v1/users/@me/server-folders", headers=alice, json={"name": "游戏"}
    )
    assert duplicate.status_code == 409

    blank = await client.post(
        "/api/v1/users/@me/server-folders", headers=alice, json={"name": "   "}
    )
    assert blank.status_code == 400

    renamed = await client.patch(
        f"/api/v1/users/@me/server-folders/{folder['id']}",
        headers=alice,
        json={"name": "开黑"},
    )
    assert renamed.status_code == 200, renamed.text
    assert renamed.json()["name"] == "开黑"

    colored = await client.patch(
        f"/api/v1/users/@me/server-folders/{folder['id']}",
        headers=alice,
        json={"color": 0xEB459E},
    )
    assert colored.status_code == 200, colored.text
    assert colored.json()["color"] == 0xEB459E

    invalid_color = await client.patch(
        f"/api/v1/users/@me/server-folders/{folder['id']}",
        headers=alice,
        json={"color": 0x1000000},
    )
    assert invalid_color.status_code == 422

    collapsed = await client.patch(
        f"/api/v1/users/@me/server-folders/{folder['id']}",
        headers=alice,
        json={"collapsed": True},
    )
    assert collapsed.status_code == 200, collapsed.text
    assert collapsed.json()["collapsed"] is True

    listed = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    assert [row["name"] for row in listed.json()["folders"]] == ["开黑"]

    deleted = await client.delete(
        f"/api/v1/users/@me/server-folders/{folder['id']}", headers=alice
    )
    assert deleted.status_code == 204
    listed = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    assert listed.json() == {"folders": []}


async def test_server_folder_membership(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]
    server_id = world["server"]["id"]
    other = await create_server(client, alice, "第二个服务器")
    bob_server = await create_server(client, bob, "Bob 的服务器")

    first = (
        await client.post(
            "/api/v1/users/@me/server-folders", headers=alice, json={"name": "主分组"}
        )
    ).json()
    second = (
        await client.post(
            "/api/v1/users/@me/server-folders", headers=alice, json={"name": "副分组"}
        )
    ).json()

    assigned = await client.patch(
        f"/api/v1/users/@me/server-folders/{first['id']}",
        headers=alice,
        json={"server_ids": [server_id, other["id"], server_id]},
    )
    assert assigned.status_code == 200, assigned.text
    assert assigned.json()["server_ids"] == [server_id, other["id"]]

    moved = await client.patch(
        f"/api/v1/users/@me/server-folders/{second['id']}",
        headers=alice,
        json={"server_ids": [other["id"]]},
    )
    assert moved.status_code == 200, moved.text
    assert moved.json()["server_ids"] == [other["id"]]

    listed = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    by_id = {row["id"]: row for row in listed.json()["folders"]}
    assert by_id[first["id"]]["server_ids"] == [server_id]
    assert by_id[second["id"]]["server_ids"] == [other["id"]]

    foreign = await client.patch(
        f"/api/v1/users/@me/server-folders/{first['id']}",
        headers=alice,
        json={"server_ids": [bob_server["id"]]},
    )
    assert foreign.status_code == 400

    missing = await client.patch(
        f"/api/v1/users/@me/server-folders/{first['id']}",
        headers=alice,
        json={"server_ids": ["missing"]},
    )
    assert missing.status_code == 400


async def test_server_folder_isolated_per_user(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    bob = world["bob"]

    folder = (
        await client.post(
            "/api/v1/users/@me/server-folders", headers=alice, json={"name": "私有"}
        )
    ).json()

    bob_list = await client.get("/api/v1/users/@me/server-folders", headers=bob)
    assert bob_list.json() == {"folders": []}

    patched = await client.patch(
        f"/api/v1/users/@me/server-folders/{folder['id']}",
        headers=bob,
        json={"name": "劫持"},
    )
    assert patched.status_code == 404

    deleted = await client.delete(
        f"/api/v1/users/@me/server-folders/{folder['id']}", headers=bob
    )
    assert deleted.status_code == 404

    alice_list = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    assert alice_list.json()["folders"][0]["name"] == "私有"


async def test_server_folder_order(client: AsyncClient, world: dict) -> None:
    alice = world["alice"]
    server_id = world["server"]["id"]
    created = []
    for name in ("一", "二", "三"):
        row = (
            await client.post(
                "/api/v1/users/@me/server-folders", headers=alice, json={"name": name}
            )
        ).json()
        created.append(row)

    order = [created[2]["id"], created[0]["id"], created[1]["id"]]
    reordered = await client.put(
        "/api/v1/users/@me/server-folders/order", headers=alice, json={"order": order}
    )
    assert reordered.status_code == 200, reordered.text
    assert [row["id"] for row in reordered.json()["folders"]] == order
    assert [row["position"] for row in reordered.json()["folders"]] == [0, 1, 2]

    listed = await client.get("/api/v1/users/@me/server-folders", headers=alice)
    assert [row["id"] for row in listed.json()["folders"]] == order

    partial = await client.put(
        "/api/v1/users/@me/server-folders/order",
        headers=alice,
        json={"order": order[:2]},
    )
    assert partial.status_code == 400

    duplicate = await client.put(
        "/api/v1/users/@me/server-folders/order",
        headers=alice,
        json={"order": [order[0], order[0], order[1]]},
    )
    assert duplicate.status_code == 400

    missing = await client.put(
        "/api/v1/users/@me/server-folders/order",
        headers=alice,
        json={"order": [order[0], order[1], "missing"]},
    )
    assert missing.status_code == 400

    # 成员顺序保存在 server_ids 中，重新读取保持原顺序。
    first = (await client.get("/api/v1/users/@me/server-folders", headers=alice)).json()[
        "folders"
    ][0]
    assigned = await client.patch(
        f"/api/v1/users/@me/server-folders/{first['id']}",
        headers=alice,
        json={"server_ids": [server_id]},
    )
    assert assigned.status_code == 200
    assert assigned.json()["server_ids"] == [server_id]


async def test_server_folder_multi_device_events(client: AsyncClient, world: dict) -> None:
    from sqlalchemy import select

    from app.db import SessionLocal
    from app.models import GatewayEvent

    alice = world["alice"]
    alice_id = world["alice_user"]["id"]
    server_id = world["server"]["id"]

    folder = (
        await client.post(
            "/api/v1/users/@me/server-folders", headers=alice, json={"name": "同步"}
        )
    ).json()
    assert (
        await client.patch(
            f"/api/v1/users/@me/server-folders/{folder['id']}",
            headers=alice,
            json={"server_ids": [server_id], "collapsed": True},
        )
    ).status_code == 200
    assert (
        await client.put(
            "/api/v1/users/@me/server-folders/order",
            headers=alice,
            json={"order": [folder["id"]]},
        )
    ).status_code == 200
    assert (
        await client.delete(
            f"/api/v1/users/@me/server-folders/{folder['id']}", headers=alice
        )
    ).status_code == 204

    async with SessionLocal() as db:
        rows = (
            await db.scalars(
                select(GatewayEvent).where(
                    GatewayEvent.scope_kind == "user",
                    GatewayEvent.scope_id == alice_id,
                    GatewayEvent.event == "SERVER_FOLDERS_UPDATE",
                )
            )
        ).all()
    assert len(rows) >= 4
    assert all(row.payload == {} for row in rows)
