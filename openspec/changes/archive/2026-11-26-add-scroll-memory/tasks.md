# Tasks

## 1. 记忆与恢复

- [x] 1.1 `scroll_memory` 与 `remember_scroll_position`
- [x] 1.2 `scroll_item_message_index` 纯函数 + 单测
- [x] 1.3 `position_after_open` 恢复记忆位置
- [x] 1.4 `has_remembered_position` 与「回到最新」

## 2. 清理

- [x] 2.1 滚到底/跳最新时删除记忆
- [x] 2.2 退出登录清空
- [x] 2.3 搜索过滤中不记录

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-scroll-memory --strict` 通过
