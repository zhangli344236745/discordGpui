# Design

- `NotificationFilter` 增加 `Reminder`；`ALL` 长度 8 → 9，顺序位于 Event 后；`label()` 返回 `提醒`（i18n 已有映射 `Reminders`）。
- `matches_kind(Reminder)` 仅接受 `NotificationKind::Reminder`。
- 收件箱 `render` 已遍历 `NotificationFilter::ALL` 并调用 `matches_kind`，无需额外 UI 分支；筛选/计数自动生效。
