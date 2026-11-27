# Design

## Context

`DmChannel` 已有 `last_read_a/last_read_b`；`DmMessage` 有 `created_at`。频道回执 helper 已存在，
可把私信消息列表传给同一个 `apply_read_receipts`。

## Goals / Non-Goals

**Goals：** 私信显示真实读者与时间；非成员 404。

**Non-Goals：** 群聊回执、私信已读事件全局广播、已读时间精确到每个读者。

## Decisions

- 端点返回两方（含调用者）；客户端过滤掉自己。
- 已读时间取 `last_read` 对应消息的 `created_at`；没有已读则空字符串，客户端显示「—」。
- 客户端 `refresh_dm_read_states` 在打开私信与消息加载完成时调用。
- 复用 `apply_read_receipts`，仅数据源不同。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 每次打开多一次请求 | 仅私信会话，开销小 |
| 已读时间非真实时刻 | 用最后已读消息的发送时间近似，语义合理 |
| 双方都已读 | 只显示对方（自己已过滤） |
