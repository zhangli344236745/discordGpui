# Design

- `VoiceHistorySort`（Clone, Copy, PartialEq, Eq）：`Recent / Longest`；`label()` 中文标签；`ALL` 顺序。
- 纯函数 `sort_voice_history(records: &mut Vec<VoiceHistoryRecord>, sort: VoiceHistorySort)`：
  - Recent：`joined_at` 降序。
  - Longest：`duration_secs` 降序，时长相同按 `joined_at` 降序。
- app 状态 `voice_history_sort` 默认 Recent；`set_voice_history_sort` 更新并通知；`active_voice_history` 调用排序函数，CSV 导出复用。
- voice_history_panel 在范围/频道 chips 后追加排序 chips（`voice-sort-{label}`）。
