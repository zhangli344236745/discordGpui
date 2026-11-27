# Tasks

## 1. 客户端去重

- [x] 1.1 水合保留 `client_nonce`（频道/私信）
- [x] 1.2 `merge_message` 统一 id/nonce 合并
- [x] 1.3 私信插入复用合并逻辑
- [x] 1.4 启动恢复与结构刷新后历史去重
- [x] 1.5 乐观投票携带 nonce，响应按 nonce 替换

## 2. 服务端

- [x] 2.1 私信序列化返回 `client_nonce`
- [x] 2.2 `PollCreate` 接受 nonce 并幂等返回

## 3. 验证

- [x] 3.1 `cargo test`（82 passed，含合并/去重/水合）
- [x] 3.2 `pytest`（118 passed）
- [x] 3.3 `ruff` 无告警
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate fix-duplicate-echo --strict`
