# Design

- 纯函数 `voice_invite_sent_label(invited: usize, english: bool) -> String`：中文 `已邀请 {n} 位`，英文 `Invited {n}`。
- `DiscordApp::clear_recent_invites(cx)` 清空 `voice_invite_recent` 并通知；偏好快照自动写回空数组。
- 面板标题行在 `voice_invite_sent` 非空时追加成功色汇总文案；最近邀请区标签旁追加 `voice-invite-recent-clear` 操作。
