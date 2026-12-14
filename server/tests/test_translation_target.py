from httpx import AsyncClient

from tests.conftest import auth_headers


async def test_translation_target_setting(client: AsyncClient) -> None:
    headers = await auth_headers(client, "translate-target@example.com")

    initial = await client.get("/api/v1/users/@me/translation-target", headers=headers)
    assert initial.status_code == 200, initial.text
    assert initial.json() == {"target": ""}

    updated = await client.patch(
        "/api/v1/users/@me/translation-target",
        headers=headers,
        json={"target": "ja"},
    )
    assert updated.status_code == 200, updated.text
    assert updated.json() == {"target": "ja"}

    fetched = await client.get("/api/v1/users/@me/translation-target", headers=headers)
    assert fetched.json() == {"target": "ja"}

    automatic = await client.patch(
        "/api/v1/users/@me/translation-target",
        headers=headers,
        json={"target": "auto"},
    )
    assert automatic.status_code == 200, automatic.text
    assert automatic.json() == {"target": "auto"}

    invalid = await client.patch(
        "/api/v1/users/@me/translation-target",
        headers=headers,
        json={"target": "xx"},
    )
    assert invalid.status_code == 400
