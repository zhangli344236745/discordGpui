# Design

## Context

已读位置在 `ReadState` 与 DM `last_read_*`；现有 `CHANNEL_READ`/`DM_READ` 只发给读者自己。
回执需要让同会话其它成员知道“有人读到了”。

## Goals / Non-Goals

**Goals：** 当前会话的回执实时更新；不增加全量轮询。

**Non-Goals：** 每个消息粒度的已读事件、离线补发历史回执、群聊回执。

## Decisions

- `READ_RECEIPT` 走 server scope：同服务器在线成员收到后自行判断是否当前频道。
- `DM_READ_RECEIPT` 走 user scope，发给对话双方。
- 客户端：
  - channel 事件：`user_id != 自己` 且 `channel_id == 当前频道` 才刷新 read-states；
  - DM 事件：`user_id != 自己` 且 `dm_id == 当前私信` 才刷新。
- 刷新复用现有 `refresh_channel_read_states` / `refresh_dm_read_states`。
- 事件在 mark-read 同一事务入 outbox，提交后广播。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 频繁已读导致请求多 | 只在当前会话 + 他人事件时刷新；每次一个请求 |
| 私信双方都收到事件 | 客户端过滤自己 |
| 事件泄漏已读信息 | 只在服务器/会话范围内广播，不含消息正文 |
