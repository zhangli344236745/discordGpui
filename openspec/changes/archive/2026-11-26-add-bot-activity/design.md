# Design

## Context

Bot 账号是 `users.is_bot=True` 的用户，消息通过普通消息表写入。管理页需要「最近活动」，
与 Webhook 统计类似，可按 `author_id` 聚合服务器内消息。

## Goals / Non-Goals

**Goals：** 一眼看出 Bot 是否活跃；不依赖新表。

**Non-Goals：** 在线状态、命令调用次数、失败记录、Bot 日志。

## Decisions

- 查询：`Message JOIN Channel`，条件 `Channel.server_id=当前服务器`、
  `Message.author_id IN (本服务器 BotToken 的 bot_user_id)`、`deleted_at IS NULL`；
  按 `author_id` 分组取 `count`、`max(created_at)`、`max(id)`。
- 用最大 id 再取一次消息内容，去换行截断 80 字作为预览。
- 响应字段缺省 `0` / `null` / 空串。
- 客户端 `BotDto` 用 serde 默认值；管理页在名称下方显示统计与预览，最多两行。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| Bot 消息很多导致聚合慢 | 当前规模小；后续可为 `(author_id, channel_id)` 建索引 |
| 预览含换行 | 去空白并截断 80 字 |
| Bot 被撤销后列表不显示 | 与现有行为一致，只列出未撤销 token |
