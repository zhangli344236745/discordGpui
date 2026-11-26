# Design

## Context

上一轮已按 `payload.webhook_id` 聚合出投递数与最近时间。取最新内容只需在同一聚合里再加
`max(Message.id)`，再用一次 `IN` 查询取回正文。

## Goals / Non-Goals

**Goals：** 管理页直接看到最近投递内容；旧客户端不受影响。

**Non-Goals：** 完整投递历史分页、重发/删除单条投递、失败记录。

## Decisions

- 聚合查询增加 `func.max(Message.id)`，保证与雪花 id 顺序一致。
- 取回这批最新消息后，正文 `" ".join(content.split())` 去换行，截断 80 字。
- 统计元组扩展为 `(count, last_at, preview)`；缺省空字符串。
- 客户端仅在 `last_delivery_preview` 非空时多渲染一行灰色「最近：…」，并 `truncate()`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 最新消息被删除 | 聚合已过滤 `deleted_at`，自动退回到剩余最新一条 |
| 内容很长撑破卡片 | 后端 80 字截断 + 前端单行省略 |
| 额外一次查询 | 只查本轮 Webhook 的最新 id，数量很少 |
