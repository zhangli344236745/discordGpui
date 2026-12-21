# Design

- 纯函数 `voice_invite_note(note: &str) -> String`：trim 后截断 200 字符。
- `voice_invite_message_with_note(channel, code, note) -> String`：基础文案 + 若附言非空则追加 `\n{note}`；`voice_invite_message` 保持无附言包装。
- 状态 `voice_invite_note: Entity<InputState>`（占位「邀请附言（可选）」），在 `new` 创建并订阅 Change 通知重绘。
- 单人邀请与批量邀请在 spawn 前读取并规范化附言，使用 `voice_invite_message_with_note` 作为私信正文。
- 邀请面板在「邀请全部在线」按钮下方显示附言输入框。
