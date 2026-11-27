import pytest

from app.db import SessionLocal
from app.services import link_preview


def test_first_url_strips_trailing_punctuation() -> None:
    assert link_preview.first_url("看这个 https://example.com/a?b=1。") == "https://example.com/a?b=1"
    assert link_preview.first_url("没有链接") is None
    assert link_preview.first_url("https://a.com, https://b.com") == "https://a.com"


def test_parse_html_reads_open_graph_and_resolves_image() -> None:
    html = """
    <html><head>
      <title>Fallback</title>
      <meta property="og:title" content="标题">
      <meta property="og:description" content="摘要">
      <meta property="og:site_name" content="站点">
      <meta property="og:image" content="/cover.png">
    </head></html>
    """
    parsed = link_preview.parse_html(html, "https://example.com/post")
    assert parsed["title"] == "标题"
    assert parsed["description"] == "摘要"
    assert parsed["site_name"] == "站点"
    assert parsed["image"] == "https://example.com/cover.png"


def test_parse_html_falls_back_to_title_tag() -> None:
    parsed = link_preview.parse_html("<title>普通标题</title>", "https://example.com")
    assert parsed["title"] == "普通标题"


def test_private_and_local_targets_are_rejected() -> None:
    assert not link_preview._valid_url("http://127.0.0.1/")
    assert not link_preview._valid_url("http://localhost/")
    assert not link_preview._valid_url("file:///etc/passwd")
    assert not link_preview._valid_url("http://10.0.0.1/")
    assert not link_preview._valid_url("https://example.com:8443/")


@pytest.mark.asyncio
async def test_preview_cache_avoids_refetch(client) -> None:
    calls = {"count": 0}

    async def fake_download(url: str):
        calls["count"] += 1
        return url, "<meta property='og:title' content='缓存标题'>"

    original = link_preview._download
    link_preview._download = fake_download  # type: ignore[assignment]
    try:
        async with SessionLocal() as db:
            first = await link_preview.fetch(db, "https://example.com/cache")
            second = await link_preview.fetch(db, "https://example.com/cache")
        assert first is not None and first["title"] == "缓存标题"
        assert second is not None and second["title"] == "缓存标题"
        assert calls["count"] == 1
    finally:
        link_preview._download = original  # type: ignore[assignment]
