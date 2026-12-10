# Design

## 数据

- `servers.welcome_channel_id`：文字频道 ID，None 表示关闭。
- PATCH 服务器设置时校验频道属于该服务器且为 text。

## 消息

- 首次使用时创建系统机器人用户（`system@discord-gpui.local`，`is_bot=true`）。
- 加入成功后写入消息：`欢迎 {display_name} 加入 {server.name}！`。
- 序列化后通过 outbox 广播 `MESSAGE_CREATE`，提交后推送。
- 频道不存在或类型不符时跳过。
- 不额外发送通知，避免与加入通知重复。

## 客户端

- 概览页显示「入群欢迎消息」频道 Chip。
- 切换后 PATCH；失败回滚并提示。
- 旧快照无字段默认关闭。
