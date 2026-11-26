# Tasks

## 1. 后端

- [x] 1.1 `POST /servers/{id}/webhooks/{id}/test`
- [x] 1.2 生成 Bot 消息、写入 payload、广播 `MESSAGE_CREATE`
- [x] 1.3 复用 Webhook 限流并校验撤销状态
- [x] 1.4 `test_bots.py` 覆盖测试投递与统计

## 2. 客户端

- [x] 2.1 `api::test_webhook`
- [x] 2.2 `test_webhook` 方法：提示、刷新统计、离线提示
- [x] 2.3 管理页「测试」按钮

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-webhook-test --strict` 通过
