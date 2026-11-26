# Design

## Context

Webhook 投递的消息会把 `webhook_id` 写进 `payload`，因此无需新增列即可统计。列表接口目前
只读 `webhooks` 表。

## Goals / Non-Goals

**Goals：** 一眼看出 Webhook 是否工作、投递了多少、最近一次何时。

**Non-Goals：** 投递明细列表、失败重试记录、按时间段统计。

## Decisions

- 用 SQLAlchemy JSON 表达式 `Message.payload["webhook_id"].as_string()` 分组：
  `count(*)` 与 `max(created_at)`，过滤 `deleted_at is null`。
- 只统计本次返回的未撤销 Webhook；结果回填成响应字段，缺省 `0` / `null`。
- SQLite 与 Postgres 都支持 JSON 字段取值；数据量靠现有频道/时间索引兜底，当前规模无需额外索引。
- 客户端 `WebhookDto` 增加默认字段；管理页在名称下方显示一行灰色统计，
  时间复用 `hydrate::short_time`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 大表全表扫描 | 仅统计未撤销 Webhook，且消息量当前很小；后续可为 payload 建表达式索引 |
| 已删除消息计入 | 查询显式过滤 `deleted_at is null` |
| 旧后端无字段 | 客户端 serde 默认值，显示「尚未投递」 |
