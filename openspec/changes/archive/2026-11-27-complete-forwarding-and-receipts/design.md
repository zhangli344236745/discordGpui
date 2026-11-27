# Design

## Context

- 频道转发接口已存在，但 origin 字段与客户端 `ForwardOrigin` 不匹配，客户端也从未调用。
- 私信消息表是 `dm_messages`，序列化用 `dm_service.message_out`，事件为 `MESSAGE_CREATE` + `dm_id`。
- 已读位置按频道存在 `read_states`，包含 user_id 与 last_read_message_id。

## Goals / Non-Goals

**Goals：** 转发真正落库并广播；私信可收/可发；已读回执显示真实读者。

**Non-Goals：** 转发附件/贴纸的完整复制、转发计数、私信已读回执详情、跨频道批量转发。

## Decisions

- 服务端 origin 统一：`label`（`#频道`/`@好友`）、`is_dm`、`server`、`channel`，客户端直接
  反序列化为 `ForwardOrigin`。
- 来源判定：先查 `Message`，不存在再查 `DmMessage` 并校验 DM 参与者。
- 目标判定：频道 → 校验 SEND_MESSAGES；私信 → 校验参与者/屏蔽，写 `DmMessage`、更新
  last_message/last_read、通知对方、给双方广播。
- 客户端在线转发：解析目标远程 id，异步调用接口；不本地插入，等待事件避免重复。
  离线保留本地插入。
- 已读回执：
  - read-states 追加 name/color；
  - 打开频道与消息加载完成时各刷新一次；
  - 自己消息按 id 字符串比较 last_read，生成 `ReadReceipt`；
  - 读者为空则 `Delivered`，否则 `Read`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 旧转发消息 origin 字段不全 | 解析失败时退回普通消息，不影响加载 |
| 私信转发重复本地+事件 | 在线时不再本地插入 |
| 已读刷新增加请求 | 仅频道打开/加载完成各一次 |
| 私信已读无接口 | 本轮只做频道回执，私信后续补 |
