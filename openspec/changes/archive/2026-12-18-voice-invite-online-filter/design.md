# Design

- 状态 `voice_invite_online_only: bool` 默认 false；`toggle_voice_invite_online_only(cx)` 切换并通知；演示重置清零。
- 纯函数 `invite_friend_visible(online: bool, name: &str, query: &str, online_only: bool) -> bool` = `(!online_only || online) && invite_friend_matches(name, query)`。
- UI：
  - 搜索输入行改为横向：输入框 flex_1 + `filter_chip("仅看在线", ..., "voice-invite-online-only", ...)`。
  - 好友列表过滤改用 `invite_friend_visible`；最近邀请快捷项在仅看在线时过滤掉非在线好友（通过 `app.friends` 查询在线状态）。
  - 空态优先级：有搜索词→「没有匹配的好友」；仅看在线→「暂无在线好友」；否则「暂无好友可邀请」。
