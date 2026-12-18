# Design

- 状态 `voice_invite_sent: HashSet<String>`：邀请成功回调中插入好友名；`leave_voice`、切换语音频道（`toggle_voice` 设置新频道时）、`reset_session` 与演示重置清空；最近邀请 `voice_invite_recent` 不受影响。
- 纯函数 `voice_invite_action_label(in_channel, sending, invited) -> &'static str` 返回「已在频道 / 正在发送邀请… / 已邀请 / 发送邀请」中文键，UI 通过 `i18n::t` 翻译显示。
- 好友行颜色：已在频道或发送中使用 text_dim，已邀请使用 success，其余 accent；已邀请仍可再次点击发送（不阻止重复邀请）。
