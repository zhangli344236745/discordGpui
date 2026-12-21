# Design

- 纯函数 `remove_recent_invite(recent: &mut Vec<String>, name: &str) -> bool`：存在则移除并返回 true。
- `DiscordApp::remove_recent_invite(name, cx)` 调用纯函数并通知（偏好快照自动保存）。
- 最近邀请 chip 拆为名称点击区（`voice-invite-recent-{index}`，点击再次邀请）与 × 按钮（`voice-invite-recent-remove-{index}`，点击移除）。
