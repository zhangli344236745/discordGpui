"""链接预览：抓取页面 OpenGraph 元数据并缓存。

安全约束：
- 仅 http/https，端口限 80/443；
- 解析域名后拒绝私有 / 回环 / 链路本地 / 保留 / 组播地址；
- 手动跟随最多 3 次重定向，每次重新校验；
- 3 秒超时，最多读取 512KB，仅接受 text/html。
"""

from __future__ import annotations

import ipaddress
import re
import socket
from datetime import UTC, datetime, timedelta
from html.parser import HTMLParser
from urllib.parse import urljoin, urlparse

import httpx
from sqlalchemy import select
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.models import LinkPreview

URL_RE = re.compile(r"https?://[^\s<>\"'）】]+", re.IGNORECASE)
TRAILING = ".,;:!?)]}，。；：！？）】"


def first_url(text: str) -> str | None:
    match = URL_RE.search(text)
    if match is None:
        return None
    return match.group(0).rstrip(TRAILING)


def _public_host(host: str) -> bool:
    try:
        infos = socket.getaddrinfo(host, None)
    except OSError:
        return False
    for info in infos:
        raw = info[4][0]
        try:
            address = ipaddress.ip_address(raw)
        except ValueError:
            return False
        if (
            address.is_private
            or address.is_loopback
            or address.is_link_local
            or address.is_multicast
            or address.is_reserved
            or address.is_unspecified
        ):
            return False
    return True


def _valid_url(url: str) -> bool:
    parsed = urlparse(url)
    if parsed.scheme not in ("http", "https"):
        return False
    if parsed.port not in (None, 80, 443):
        return False
    host = parsed.hostname or ""
    if not host or host == "localhost" or host.endswith(".local"):
        return False
    return _public_host(host)


class _MetaParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.meta: dict[str, str] = {}
        self.title = ""
        self._in_title = False

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        if tag == "title":
            self._in_title = True
            return
        if tag != "meta":
            return
        data = {key.lower(): (value or "") for key, value in attrs}
        name = (data.get("property") or data.get("name") or "").lower()
        content = data.get("content", "").strip()
        if name and content and name not in self.meta:
            self.meta[name] = content

    def handle_endtag(self, tag: str) -> None:
        if tag == "title":
            self._in_title = False

    def handle_data(self, data: str) -> None:
        if self._in_title and not self.title:
            self.title = data.strip()


def parse_html(html: str, base_url: str) -> dict:
    parser = _MetaParser()
    try:
        parser.feed(html)
    except Exception:  # pragma: no cover - 畸形 HTML 不影响服务
        pass
    meta = parser.meta

    def pick(*keys: str) -> str:
        for key in keys:
            value = meta.get(key)
            if value:
                return value
        return ""

    title = pick("og:title", "twitter:title") or parser.title
    description = pick("og:description", "twitter:description", "description")
    site_name = pick("og:site_name")
    image = pick("og:image", "twitter:image")
    if image:
        image = urljoin(base_url, image)
        if not image.startswith(("http://", "https://")):
            image = ""
    return {
        "url": base_url,
        "title": title[:200],
        "description": description[:400],
        "image": image,
        "site_name": site_name[:80] or (urlparse(base_url).hostname or ""),
        "color": 0x5865F2,
    }


async def _download(url: str) -> tuple[str, str] | None:
    headers = {"User-Agent": "discord-gpui-preview/1.0"}
    async with httpx.AsyncClient(timeout=settings.link_preview_timeout, headers=headers) as client:
        current = url
        for _ in range(4):
            if not _valid_url(current):
                return None
            async with client.stream("GET", current, follow_redirects=False) as response:
                if response.status_code in (301, 302, 303, 307, 308):
                    location = response.headers.get("location", "")
                    if not location:
                        return None
                    current = urljoin(current, location)
                    continue
                if response.status_code != 200:
                    return None
                content_type = response.headers.get("content-type", "")
                if "text/html" not in content_type.lower():
                    return None
                chunks: list[bytes] = []
                total = 0
                async for chunk in response.aiter_bytes():
                    total += len(chunk)
                    if total > settings.link_preview_max_bytes:
                        break
                    chunks.append(chunk)
                charset = response.encoding or "utf-8"
                return current, b"".join(chunks).decode(charset, errors="ignore")
    return None


async def fetch(db: AsyncSession, url: str) -> dict | None:
    """读取缓存或抓取；成功缓存 7 天，失败缓存 1 小时避免反复请求。"""
    now = datetime.now(UTC)
    cached = await db.scalar(select(LinkPreview).where(LinkPreview.url == url))
    if cached is not None:
        fetched_at = cached.fetched_at
        if fetched_at.tzinfo is None:
            fetched_at = fetched_at.replace(tzinfo=UTC)
        age = now - fetched_at
        if cached.ok and age < timedelta(days=7):
            return cached.payload()
        if not cached.ok and age < timedelta(hours=1):
            return None

    result: dict | None = None
    try:
        fetched = await _download(url)
        if fetched is not None:
            final_url, html = fetched
            result = parse_html(html, final_url or url)
            if not result["title"] and not result["description"] and not result["image"]:
                result = None
    except Exception:
        result = None

    if cached is None:
        cached = LinkPreview(url=url)
        db.add(cached)
    cached.ok = result is not None
    cached.fetched_at = now
    if result is not None:
        cached.title = result["title"]
        cached.description = result["description"]
        cached.image = result["image"]
        cached.site_name = result["site_name"]
        cached.color = result["color"]
    await db.commit()
    return result
