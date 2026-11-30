# Proposal

## Why

群消息历史接口按消息逐条查询作者、附件与回应，50 条消息会产生上百次 SQL；客户端图片缓存无上限，长时间浏览大量表情/附件会持续增长内存。

## What Changes

- 群消息历史改为批量加载作者、附件、回应后统一序列化，查询次数从 O(N) 降为常数级。
- 新增回归测试：20 条群消息历史 SELECT 次数不超过 12。
- 客户端图片缓存改为有上限的 FIFO 缓存（256 项），超限淘汰最早加载项。
- 增加缓存淘汰与覆盖的单元测试。

**BREAKING**：无。接口响应结构不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群消息历史批量序列化。
- `commercial-client-resilience`：客户端图片缓存上限。

## Impact

- **后端**：`api/v1/group_dms.py`、`tests/test_group_dm.py`。
- **客户端**：`app.rs`。
- **验证**：pytest、ruff、cargo test、client-e2e。
