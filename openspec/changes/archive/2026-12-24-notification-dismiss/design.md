# Design

- 纯函数 `dismiss_notification_key(cleared: &mut Vec<String>, key: &str) -> bool`：空键忽略；已存在返回 false；否则加入并返回 true。
- `DiscordApp::dismiss_notification(index, cx)` 取当前通知的稳定 key（服务端 id 或目标键）加入 `cleared_notifications` 并通知；`notifications()` 已过滤该集合。
- 通知卡片右侧操作列新增「移除」按钮（`inbox-dismiss-{index}`），使用通知原索引。
