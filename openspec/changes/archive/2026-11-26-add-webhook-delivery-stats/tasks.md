# Tasks

## 1. 后端

- [x] 1.1 Webhook 列表按 `payload.webhook_id` 聚合投递数与最近时间
- [x] 1.2 过滤已删除消息，缺省返回 0 / null
- [x] 1.3 `test_bots.py` 断言投递统计

## 2. 客户端

- [x] 2.1 `WebhookDto` 增加 `delivery_count` / `last_delivery_at`
- [x] 2.2 管理页显示「已投递 N 条 · 最近 HH:MM」/「尚未投递」

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-webhook-delivery-stats --strict` 通过
