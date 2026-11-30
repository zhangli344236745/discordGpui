# Tasks

## 1. 后端

- [x] 1.1 群消息为其他成员创建通知
- [x] 1.2 `GET /group-dms/{id}` 单群摘要
- [x] 1.3 测试：通知目标/内容、未读与已读

## 2. 客户端

- [x] 2.1 NotificationTarget::Group 与点击打开
- [x] 2.2 非当前群消息改为拉取摘要校准
- [x] 2.3 群通知参与私信筛选/服务器筛选
- [x] 2.4 打开群后未读清零

## 3. 验证

- [x] 3.1 `pytest tests/test_group_dm.py`（5 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate group-notifications-unread --strict`
