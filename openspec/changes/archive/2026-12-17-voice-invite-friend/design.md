# Design

- 状态：`voice_invite_open: bool`、`voice_invite_sending: Option<String>`、`voice_invite_notice: Option<String>`；`leave_voice`、重置会话与演示重置时清理。
- 纯函数 `voice_invite_message(channel: &str, code: &str) -> String`：生成「来语音频道「{channel}」一起聊：discord.gg/{code}」。
- `invite_friend_to_voice(friend, cx)`：
  - 校验当前语音频道 id、在线状态与防重复发送。
  - 解析已有 `remote.dms[friend]`，否则从 `remote.friends`/`remote.people` 取 user_id 后调用 `open_dm` 获得会话 id。
  - 异步创建邀请（`expiry=1h`, `max_uses=1`）→ 取 code → 发送私信（带唯一 client nonce）→ 更新 `voice_invite_notice`。
  - 失败保留面板并显示 `发送邀请失败：...`。
- UI：底栏新增 `voice-room-invite` 按钮；面板含好友行 `voice-invite-friend-{index}` 与关闭按钮 `voice-invite-close`，前 8 位排序为在线优先。
