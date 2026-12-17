# Design

- `NotificationTarget` 增加 `Event { server: usize, channel: String, event_id: String }`。
  - `notification_key`：`event:{server}:{event_id}:{title}`，使同一活动的提醒与已开始通知互不覆盖。
  - `notification_target_key`：沿用频道目标 key（`channel:{server_name}:{channel}`），静音频道时同时静音活动通知。
  - `target_matches_server` 与收件箱“按服务器筛选/来源”将 Event 归入对应服务器。
- 纯函数 `local_event_notifications(server_index, server_name, server_color, events)`：
  - 仅处理 `is_attending("你")` 且归属该服务器的活动；
  - `Upcoming` 且 `reminder_minutes > 0` 且 `starts_in_minutes <= reminder_minutes`：生成 `活动提醒：{title}`；
  - `Live`：生成 `活动已开始：{title}`；
  - 目标为 `Event`，频道使用活动绑定的 `channel`。
  - `aggregated_notifications` 仅在离线/演示路径追加这些本地通知。
- `event_for_channel(server, channel)`：在目标服务器的活动中查找绑定该频道的活动，优先进行中。
- 点击通知：
  - `NotificationTarget::Event` 直接走活动通知跳转。
  - `NotificationTarget::Channel` 且 `notification.kind == NotificationKind::Event` 时同样走活动通知跳转（服务端事件通知保持 `target_kind=channel` 的既有契约）。
  - `open_event_notification` 设置活动频道并刷新会话，选中活动并打开日程面板；若 `event_channel_joinable` 则调用 `join_event_channel`，否则写提示。
