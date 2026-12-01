import json
import secrets
from datetime import UTC, datetime

from fastapi import APIRouter, Depends, Header
from sqlalchemy import select, text
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.db import get_db
from app.errors import not_found
from app.models import ErrorEvent
from app.realtime.bus import bus
from app.services import catalog

router = APIRouter(tags=["system"])

HELP_ARTICLES = [
    (
        "入门",
        "第一次打开",
        "三个区域：服务器栏、频道栏、聊天区。",
        "点服务器切换社区；点频道切换会话；底部齿轮进设置。",
    ),
    (
        "入门",
        "创建自己的服务器",
        "服务器栏底部 + 可以建服务器，也可以选模板。",
        "模板会一次铺好分类、文字 / 语音 / 论坛频道和欢迎屏幕。",
    ),
    ("入门", "加入别人的服务器", "用邀请链接或探索页。", "探索页按分类浏览公开服务器，加入后自动弹欢迎屏幕。"),
    ("消息", "发送与编辑", "Enter 发送，Shift+Enter 换行。", "自己的消息可以在菜单里编辑，编辑历史会保留。"),
    ("消息", "回复与话题", "回复会带引用条，话题在右侧独立面板。", "点引用条能跳回原消息并高亮。"),
    ("消息", "表情、贴纸与 GIF", "输入框右侧的三个按钮。", "表情也可以直接加到消息上作为回应。"),
    ("消息", "搜索", "标题栏放大镜进入搜索中心。", "支持 from: / has: / after: / before: 过滤。"),
    ("会话", "好友与私信", "好友页五个标签；点好友即建私信。", "消息请求会在侧栏单独提示。"),
    ("会话", "通知与静音", "频道右键或标题栏铃铛。", "频道可以跟随服务器默认级别。"),
    ("语音", "连接语音频道", "点语音频道即连接。", "底部状态条展开房间面板，可以静音或移出成员。"),
    ("语音", "私信通话", "私信标题栏的电话 / 摄像头按钮。", "通话与语音频道互斥。"),
    ("设置", "主题与数据", "设置 → 外观 / 数据与存储。", "浅色主题会真正切换整套色板。"),
]


@router.get("/status")
async def service_status(db: AsyncSession = Depends(get_db)) -> dict:
    db_ok = True
    try:
        await db.execute(text("SELECT 1"))
    except Exception:  # pragma: no cover - 只在 DB 故障时触发
        db_ok = False
    components = [
        {"key": "api", "name": "API", "status": "operational"},
        {
            "key": "database",
            "name": "数据库",
            "status": "operational" if db_ok else "degraded",
        },
        {
            "key": "realtime",
            "name": "实时网关",
            "status": "operational",
            "detail": f"{bus.size} 个连接",
        },
        {
            "key": "voice",
            "name": "语音与视频",
            "status": "operational" if settings.livekit_url else "degraded",
        },
        {"key": "media", "name": "附件与图片", "status": "operational"},
    ]
    degraded = any(item["status"] != "operational" for item in components)
    return {
        "status": "degraded" if degraded else "operational",
        "components": components,
        "checked_at": datetime.now(UTC).isoformat().replace("+00:00", "Z"),
    }


@router.get("/releases/latest")
async def latest_release(platform: str = "macos", arch: str = "arm64") -> dict:
    path = settings.releases_manifest_path
    if not path.exists():
        raise not_found("发布清单")
    try:
        manifest = json.loads(path.read_text())
    except (OSError, ValueError):
        raise not_found("发布清单") from None
    row = manifest.get("platforms", {}).get(f"{platform}-{arch}")
    if row is None:
        row = manifest.get("platforms", {}).get(f"{platform}-universal")
    if row is None:
        raise not_found("发布清单")
    return {
        "version": manifest.get("version", ""),
        "notes": manifest.get("notes", ""),
        "published_at": manifest.get("published_at", ""),
        "minimum_os": manifest.get("minimum_os", ""),
        **row,
    }


@router.get("/ops/errors")
async def list_errors(
    x_ops_token: str = Header(default="", alias="X-Ops-Token"),
    db: AsyncSession = Depends(get_db),
) -> dict:
    if not settings.ops_token or not secrets.compare_digest(
        x_ops_token, settings.ops_token
    ):
        raise not_found("接口")
    rows = (
        await db.scalars(
            select(ErrorEvent).order_by(ErrorEvent.last_seen.desc()).limit(50)
        )
    ).all()
    return {
        "items": [
            {
                "fingerprint": row.fingerprint,
                "kind": row.kind,
                "message": row.message,
                "path": row.path,
                "method": row.method,
                "status": row.status,
                "count": row.count,
                "request_id": row.request_id,
                "trace_id": row.trace_id,
                "first_seen": row.first_seen.isoformat().replace("+00:00", "Z"),
                "last_seen": row.last_seen.isoformat().replace("+00:00", "Z"),
            }
            for row in rows
        ]
    }


@router.get("/health")
async def health(db: AsyncSession = Depends(get_db)) -> dict:
    db_ok = True
    try:
        await db.execute(text("SELECT 1"))
    except Exception:  # pragma: no cover - 只在 DB 故障时触发
        db_ok = False
    return {
        "status": "ok" if db_ok else "degraded",
        "db": db_ok,
        "livekit": bool(settings.livekit_url),
        "gateway_connections": bus.size,
    }


@router.get("/config")
async def config() -> dict:
    return {
        "api_version": "v1",
        "upload_max_bytes": settings.upload_max_bytes,
        "gif_categories": catalog.GIF_CATEGORIES,
        "voice_region": "local",
        "features": {
            "forum": True,
            "voice": True,
            "automod": True,
            "boosts": True,
            "templates": True,
        },
    }


@router.get("/stickers")
async def sticker_packs() -> list[dict]:
    return catalog.sticker_packs_out()


@router.get("/gifs")
async def gif_categories() -> list[dict]:
    items = catalog.gifs_out()
    return [
        {"name": name, "count": sum(1 for item in items if item["category"] == name)}
        for name in catalog.GIF_CATEGORIES
    ]


@router.get("/gifs/search")
async def gif_search(q: str = "", category: str = "") -> list[dict]:
    items = catalog.gifs_out()
    if category and category != "全部":
        items = [item for item in items if item["category"] == category]
    if q:
        needle = q.lower()
        items = [
            item
            for item in items
            if needle in item["title"].lower()
            or any(needle in tag for tag in item["tags"])
            or needle in item["category"]
        ]
    return items


@router.get("/help/articles")
async def help_articles() -> list[dict]:
    return [
        {"id": str(i), "category": cat, "title": title, "summary": summary, "body": body}
        for i, (cat, title, summary, body) in enumerate(HELP_ARTICLES, start=1)
    ]
