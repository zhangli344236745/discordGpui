"""媒体安全扫描：把文件提交到外部扫描服务。"""

from __future__ import annotations

import logging

import httpx

from app.config import settings

log = logging.getLogger("server.media_scan")


class MaliciousMedia(Exception):
    pass


class ScanUnavailable(Exception):
    pass


def is_configured() -> bool:
    return bool(settings.media_scan_url.strip())


async def scan(data: bytes, filename: str, mime: str) -> None:
    """未配置时直接通过；恶意文件抛 MaliciousMedia，服务不可用抛 ScanUnavailable。"""
    if not is_configured():
        return
    headers = {}
    if settings.media_scan_key:
        headers["Authorization"] = f"Bearer {settings.media_scan_key}"
    files = {"file": (filename or "upload.bin", data, mime or "application/octet-stream")}
    try:
        async with httpx.AsyncClient(timeout=settings.media_scan_timeout_seconds) as client:
            response = await client.post(settings.media_scan_url, headers=headers, files=files)
    except httpx.HTTPError as error:
        raise ScanUnavailable(str(error)) from error
    if response.status_code >= 400:
        raise ScanUnavailable(f"扫描服务返回 {response.status_code}")
    try:
        payload = response.json()
    except ValueError:
        raise ScanUnavailable("扫描响应不是 JSON") from None
    clean = payload.get("clean")
    if clean is False or payload.get("malicious") is True:
        reason = str(payload.get("reason") or "检测到恶意内容")
        raise MaliciousMedia(reason)
    if clean is not True and payload.get("malicious") is not False:
        raise ScanUnavailable("扫描响应缺少 clean 字段")
