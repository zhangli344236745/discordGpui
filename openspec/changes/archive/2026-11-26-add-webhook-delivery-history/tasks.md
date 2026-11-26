# Tasks

## 1. 后端

- [x] 1.1 窗口函数取每个 Webhook 最近 5 条投递
- [x] 1.2 响应增加 `recent_deliveries`（id/摘要/时间）
- [x] 1.3 `test_bots.py` 断言最近投递内容

## 2. 客户端

- [x] 2.1 `WebhookDeliveryDto` 与 DTO 字段
- [x] 2.2 管理页「最近投递」列表（时间 + 单行摘要）

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-webhook-delivery-history --strict` 通过
