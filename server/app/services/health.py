"""共享健康检查组件定义，供 /status 与采样任务使用。"""

from sqlalchemy import text
from sqlalchemy.ext.asyncio import AsyncSession

from app.config import settings
from app.realtime.bus import bus


async def components(db: AsyncSession) -> list[dict]:
    db_ok = True
    try:
        await db.execute(text("SELECT 1"))
    except Exception:  # pragma: no cover - 只在 DB 故障时触发
        db_ok = False
    return [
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


def overall(items: list[dict]) -> str:
    return (
        "degraded"
        if any(item["status"] != "operational" for item in items)
        else "operational"
    )
