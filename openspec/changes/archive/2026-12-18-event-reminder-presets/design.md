# Design

- `events_panel.rs` 提醒 chip 数组改为 `[(5, "提前 5 分钟"), (15, "提前 15 分钟"), (60, "提前 1 小时"), (120, "提前 2 小时"), (0, "不提醒")]`，沿用现有 `flex_wrap`。
- 选中态仍由 `event.reminder_minutes == minutes` 决定；保存继续走 `set_event_reminder`（在线 `PUT /events/{id}/rsvp`，离线本地更新）。
- 服务端 `deliver_due` 已按 `reminder_minutes` 计算 `remind_at = starts_at - reminder_minutes`，新增测试验证 120 分钟窗口前不投递、进入窗口投递一次。
