import time

from app.config import settings
from app.ids import EPOCH_MS, new_id
from app.realtime.gateway import _cursor_expired


def test_cursor_expiry_detects_stale_events() -> None:
    # 保留窗口内的新事件可补发
    assert not _cursor_expired(new_id())

    # 超过保留窗口的游标应被判定过期，客户端需要重拉
    old_ms = int(time.time() * 1000) - (settings.gateway_event_retention_hours + 1) * 3600 * 1000
    stale = str((old_ms - EPOCH_MS) << 22)
    assert _cursor_expired(stale)

    # 非法游标按过期处理，避免静默丢事件
    assert _cursor_expired("not-a-number")
