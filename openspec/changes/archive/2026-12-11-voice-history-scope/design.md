# Design

- `VoiceHistoryScope` 提供当前频道与全部频道。
- `active_voice_history` 根据范围选源，按 joined_at 倒序排序。
- 时间范围继续过滤；导出复用同一列表。
- 进行中条目不来自历史，不受范围影响。
