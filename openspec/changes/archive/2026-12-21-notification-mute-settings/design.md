# Design

- `DiscordApp::clear_muted_notification_targets(cx)`：清空 `muted_notification_targets`，调用 `persist_notification_mutes()`，通知重绘。
- 设置页 notifications 页在其它开关之后新增 `group("已静音的通知来源")`：
  - 空列表：note_row「没有被静音的通知来源」。
  - 非空：逐行显示 `app.muted_target_label(key)` + 「取消静音」按钮（`settings-unmute-notify-{index}`，调用已有 `unmute_notification_target`）；底部「全部取消静音」（`settings-clear-muted-notify`）。
