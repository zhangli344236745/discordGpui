# Design

- 纯函数 `remember_recent_invite(recent: &mut Vec<String>, name: &str)`：移除同名后插入首位并截断到 8 项；空名忽略。
- `Preferences` 增加 `voice_recent_invites: Option<Vec<String>>`；加载时过滤空名、去重并截断 8；快照写回；演示重置清空。
- `invite_friend_to_voice` 成功回调中更新最近邀请并触发自动保存。
- 邀请面板顶部在搜索框下方展示「最近邀请」行（最多 5 个 chip，id `voice-invite-recent-{index}`），点击调用同一邀请方法。
