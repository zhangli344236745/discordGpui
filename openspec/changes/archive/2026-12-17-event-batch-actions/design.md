# Design

- 状态：`event_batch_mode: bool`、`event_batch_selected: HashSet<String>`、`event_batch_confirm: bool`；相关清理统一放在重置会话/关闭日程/切换服务器/退出批量模式。
- 纯函数 `events_to_csv(events: &[ServerEvent]) -> String`：UTF-8 BOM + 表头 + 逐行字段；含逗号/引号/换行的字段按 RFC 4180 加引号并双写引号。
- 方法：
  - `toggle_event_batch_mode` / `toggle_event_batch_select` / `select_all_visible_events` / `clear_event_batch_selection`。
  - `export_events_csv`：所选优先，否则可见活动；`rfd` 保存为 `events.csv`，写成功/失败写 `event_notice`。
  - `request_event_batch_delete` / `cancel_event_batch_delete` / `delete_selected_events`：本地活动即时移除；在线活动顺序执行 `DELETE`，记录成功数与首个错误，完成后刷新结构并清理确认态与已删 id；403 使用统一权限提示。
- 事件卡片在批量模式下显示勾选框（`event-select-{id}`），本次勾选独立于当前选中活动。
