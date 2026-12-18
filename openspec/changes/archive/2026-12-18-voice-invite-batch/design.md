# Design

- 目标筛选：`friends` 中 `online && !voice_friend_in_channel(name) && !voice_invite_sent.contains(name)`；收集 `(friend, existing_dm, user_id)`。
- `invite_all_online_friends(cx)`：
  - 已有发送中则忽略；无目标提示「没有可邀请的在线好友」；离线/未连接频道沿既有提示。
  - 设置 `voice_invite_sending = Some("__all_online__")` 与提示「正在发送邀请…」。
  - 异步创建邀请（`expiry=1h`, `max_uses=Some(targets.len())`）；失败提示 `发送邀请失败：...`。
  - 逐个发送私信（已有 DM 直接用，否则 assistant 用 `open_dm(user_id)`），统计成功/失败；成功好友写入已邀请集合并按原顺序记住最近邀请；提示由纯函数 `voice_invite_batch_message(sent, failed, english)` 生成。
- UI：邀请面板搜索框下方新增 `voice-invite-all-online` 按钮，显示可邀请数量与发送中状态。
