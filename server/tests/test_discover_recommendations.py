from httpx import AsyncClient

from app.db import SessionLocal
from app.models import Server, ServerMember
from tests.conftest import auth_headers, create_server


async def test_discover_recommendations(client: AsyncClient) -> None:
    owner = await auth_headers(client, "reco-owner@example.com")
    viewer = await auth_headers(client, "reco-viewer@example.com")
    viewer_me = (await client.get("/api/v1/users/@me", headers=viewer)).json()
    joined = await create_server(client, owner, "我的游戏社区")
    game = await create_server(client, owner, "游戏推荐社区")
    music = await create_server(client, owner, "音乐推荐社区")
    hot = await create_server(client, owner, "热门大社区")

    async with SessionLocal() as db:
        for item, category, tags, members in (
            (joined, "游戏", ["游戏", "开黑"], 1),
            (game, "游戏", ["游戏"], 5),
            (music, "音乐", ["音乐"], 5),
            (hot, "其他", ["闲聊"], 5000),
        ):
            row = await db.get(Server, item["id"])
            row.category = category
            row.tags = tags
            row.member_count = members
            row.discovery_status = "approved"
            row.is_public = True
        await db.commit()
    async with SessionLocal() as db:
        db.add(
            ServerMember(server_id=joined["id"], user_id=viewer_me["id"], nickname="")
        )
        await db.commit()

    result = await client.get("/api/v1/discover/recommended?limit=3", headers=viewer)
    assert result.status_code == 200, result.text
    rows = result.json()
    assert rows
    assert joined["id"] not in [row["id"] for row in rows]
    assert rows[0]["id"] == game["id"]
    assert "游戏" in rows[0]["reason"]
    assert {row["id"] for row in rows} >= {game["id"], music["id"]}
    assert hot["id"] in [row["id"] for row in rows]

    limited = await client.get("/api/v1/discover/recommended?limit=1", headers=viewer)
    assert len(limited.json()) == 1
    assert limited.json()[0]["id"] == game["id"]
    bad = await client.get("/api/v1/discover/recommended?limit=0", headers=viewer)
    assert bad.status_code == 422
