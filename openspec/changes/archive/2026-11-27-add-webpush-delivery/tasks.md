# Tasks

## 1. 依赖与配置

- [x] 1.1 添加 pywebpush
- [x] 1.2 VAPID 三个配置项
- [x] 1.3 .env 示例与运维文档

## 2. 投递

- [x] 2.1 `push.deliver` 读取端点、异步发送
- [x] 2.2 404/410 清理，其它失败保留
- [x] 2.3 outbox 在通知提交后触发
- [x] 2.4 订阅接口校验密钥并返回 delivery

## 3. 验证

- [x] 3.1 `pytest tests/test_notifications.py` 通过
- [x] 3.2 `ruff` 通过
- [x] 3.3 `openspec validate add-webpush-delivery --strict` 通过
