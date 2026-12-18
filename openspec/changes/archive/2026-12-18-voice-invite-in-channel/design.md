# Design

- 纯函数 `friend_in_voice_members(members: &[String], name: &str) -> bool`：判断名称是否在成员列表中。
- `DiscordApp::voice_friend_in_channel(name)`：已连接语音时收集 `voice_participants` 的名称（含当前用户视为已在频道）并调用纯函数。
- `invite_friend_to_voice` 在发送前检查 `voice_friend_in_channel`，命中则写提示「该好友已在当前语音频道」并返回，不创建邀请或发送私信。
- 邀请面板好友行计算 `in_channel`：显示灰色「已在频道」而非「发送邀请」，行不再呈现可发送高亮。
