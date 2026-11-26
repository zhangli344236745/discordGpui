# Tasks

## 1. 状态与过滤

- [x] 1.1 `inbox_server_filter` 与 `set_inbox_server_filter`
- [x] 1.2 纯函数 `target_matches_server` + 单测
- [x] 1.3 scoped 计数（头部 / 来源 chip / 分组 / 列表）

## 2. 已读与清除

- [x] 2.1 「全部已读」按服务器筛选发送 `ids[]` 或 `all=true`
- [x] 2.2 「清除已读」只清除当前服务器

## 3. UI

- [x] 3.1 多服务器时显示「全部服务器 / 名称 N」筛选行
- [x] 3.2 空状态区分「该服务器无通知」

## 4. 验证

- [x] 4.1 `cargo test` 通过
- [x] 4.2 `client-e2e.sh` 13 项不回归
- [x] 4.3 `openspec validate add-inbox-server-filter --strict` 通过
