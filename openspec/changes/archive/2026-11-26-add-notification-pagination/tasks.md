# Tasks

## 1. 数据与接口

- [x] 1.1 `api::notifications_before(before)` 携带 `limit=30`
- [x] 1.2 `backend_notifications` 增加 `has_more` / `loading_more` 状态
- [x] 1.3 单条通知转换复用，增量结果按 id 去重后追加

## 2. UI

- [x] 2.1 收件箱底部「加载更早的通知」按钮
- [x] 2.2 加载中显示「加载中…」并阻止重复点击
- [x] 2.3 无更多时隐藏按钮

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-notification-pagination --strict` 通过
