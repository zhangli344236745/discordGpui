# Tasks

## 1. 后端

- [x] 1.1 聚合增加 `max(id)` 并取回最新正文
- [x] 1.2 返回 `last_delivery_preview`（去换行、80 字截断）
- [x] 1.3 `test_bots.py` 断言预览内容

## 2. 客户端

- [x] 2.1 `WebhookDto.last_delivery_preview`
- [x] 2.2 管理页显示「最近：摘要」并单行省略

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-webhook-delivery-preview --strict` 通过
