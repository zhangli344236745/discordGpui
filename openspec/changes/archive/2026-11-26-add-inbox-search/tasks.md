# Tasks

## 1. 状态

- [x] 1.1 `inbox_search` / `inbox_query` 与输入订阅
- [x] 1.2 `notification_matches_query` 纯函数 + 单测
- [x] 1.3 `clear_inbox_search` 同步清空输入与过滤词

## 2. UI

- [x] 2.1 收件箱搜索框与「清除」
- [x] 2.2 计数/来源 chip/组头跟随搜索结果
- [x] 2.3 空结果显示「没有匹配的通知」

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-inbox-search --strict` 通过
