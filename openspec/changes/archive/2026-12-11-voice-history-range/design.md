# Design

- `VoiceHistoryRange` 提供 24h/7d/30d 秒阈值。
- `active_voice_history` 在服务器/频道过滤后按 `joined_at` 过滤。
- 当前进行中条目不来自历史列表，不受影响。
- 导出复用可见历史。
