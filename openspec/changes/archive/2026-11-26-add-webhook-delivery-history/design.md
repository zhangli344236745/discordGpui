# Design

## Context

`GET /servers/{id}/webhooks` 已聚合投递数与最近摘要。为展示最近 5 条，不再逐条 Webhook 查询，
而是用窗口函数按 `payload.webhook_id` 分组取前 5。

## Goals / Non-Goals

**Goals：** 一次请求拿到所有 Webhook 的最近 5 条投递；设置页直接可读。

**Non-Goals：** 翻页查看全部历史、单条重发/删除、失败投递记录。

## Decisions

- SQL 子查询：
  `row_number() over (partition by payload->>'webhook_id' order by id desc) as rn`，
  外层过滤 `rn <= 5`；SQLite 3.25+ 与 Postgres 均支持。
- 摘要与现有预览一致：`" ".join(content.split())[:80]`，避免换行撑高行。
- 响应 `recent_deliveries` 按 `(hook, rn)` 排序，保证新到旧。
- 客户端 `WebhookDeliveryDto`，管理页用 10px 单行列出时间与内容，最多 5 行。
- 仍保留 `last_delivery_preview` 字段，兼容此前调用方；UI 改为展示完整列表。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 窗口函数在旧 SQLite 不可用 | 项目 CI/开发使用现代 SQLite；Postgres 原生支持 |
| 卡片变高 | 最多 5 行、10px 字体、单行省略 |
| 投递被删除 | 查询过滤 `deleted_at`，列表自动跳过 |
