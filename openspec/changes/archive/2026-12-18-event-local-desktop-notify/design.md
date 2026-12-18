# Design

- 状态 `local_event_notified: HashSet<String>`（演示重置/切换会话清理）。
- `check_local_event_notifications(cx)` 在 `render` 开始时调用：
  - 仅 `!is_online()` 且非免打扰时执行；遍历每个服务器的 `local_event_notifications`，用 `notification_key` 去重；
  - 新通知：加入集合；`notification_sound` 且 `notifications_on` 时播放提示音；`desktop_notifications && notifications_on` 时调用 `maybe_desktop_notify(title, "event", body, Some("event:{event_id}"))`。
- `apply_deep_link` 新增 `"event"` 分支：按事件 id 找到活动与服务器索引，调用 `open_event_notification`（定位频道/日程，进行中绑定语音/Stage 时加入）。
- 事件通知自身由收件箱/通知键去重；重复渲染不会重复响铃或弹系统通知。
