# Design

## Context

Webhook 的 token 只在创建时返回，之后无法从列表拿回；管理页需要一个不暴露 token 的自测入口。

## Goals / Non-Goals

**Goals：** 管理页一键验证 Webhook 的频道绑定与投递链路。

**Non-Goals：** 自定义测试内容、测试失败重试、绕过限流。

## Decisions

- 端点放在 `servers/{id}/webhooks/{id}` 下，沿用 `server_context` 与 `MANAGE_SERVER`。
- 消息作者为该 Webhook 的 bot 用户，payload 写入 `webhook_id`/`webhook_name`，因此会进入
  投递统计与最近 5 条历史。
- 复用 Webhook 限流 key（`webhook:<id>`），避免测试按钮绕过外部投递限制。
- 广播 `MESSAGE_CREATE`，在线客户端实时收到消息；客户端成功后重新拉取 integrations。
- 内容固定，避免管理页输入与转义问题。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 测试消息污染频道 | 内容明确标注「Webhook 测试消息」 |
| 频繁点击触发限流 | 返回 429 并在客户端提示失败原因 |
| 撤销后的 Webhook 仍可测试 | 与外部投递一致，`revoked` 返回 404 |
