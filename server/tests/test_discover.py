from httpx import AsyncClient

from app.db import SessionLocal
from app.models import Server
from tests.conftest import auth_headers, create_server


async def test_discover_tags_sort_and_pagination(client: AsyncClient) -> None:
    owner = await auth_headers(client, "discover-owner@example.com")
    first = await create_server(client, owner, "游戏一")
    second = await create_server(client, owner, "音乐社")
    third = await create_server(client, owner, "游戏二")

    async with SessionLocal() as db:
        for item in (first, second, third):
            row = await db.get(Server, item["id"])
            row.discovery_status = "approved"
            row.is_public = True
        await db.commit()

    for server, category, tags in (
        (first, "游戏", ["游戏", "中文"]),
        (second, "音乐", ["音乐"]),
        (third, "游戏", ["游戏"]),
    ):
        patched = await client.patch(
            f"/api/v1/servers/{server['id']}",
            headers=owner,
            json={"category": category, "tags": tags},
        )
        assert patched.status_code == 200, patched.text
        assert patched.json()["tags"] == tags

    tagged = await client.get(
        "/api/v1/discover/servers?tag=游戏", headers=owner
    )
    assert tagged.status_code == 200, tagged.text
    assert {row["id"] for row in tagged.json()} == {first["id"], third["id"]}

    music = await client.get(
        "/api/v1/discover/servers?category=音乐", headers=owner
    )
    assert {row["id"] for row in music.json()} == {second["id"]}

    page_one = await client.get(
        "/api/v1/discover/servers?sort=new&limit=1&offset=0", headers=owner
    )
    page_two = await client.get(
        "/api/v1/discover/servers?sort=new&limit=1&offset=1", headers=owner
    )
    assert len(page_one.json()) == 1
    assert len(page_two.json()) == 1
    assert page_one.json()[0]["id"] != page_two.json()[0]["id"]

    joined = await client.post(
        f"/api/v1/discover/servers/{first['id']}/join", headers=owner
    )
    assert joined.status_code in (200, 201), joined.text
