# Proposal

## Why

`GET /dms` 对每个会话调用 `summary`：伙伴用户、最后消息、草稿、未读分别查询。会话多时启动与切换账号会产生大量 SQL。

## What Changes

- 新增 `dm_service.summaries` 批量构建私信会话摘要。
- 伙伴用户、最后消息、草稿、未读各一次查询，查询数与会话数解耦。
- 单会话摘要复用批量实现，字段保持一致。
- 新增回归测试：6 个会话的列表 SELECT 次数不超过 10。

**BREAKING**：无。响应结构不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：私信会话列表批量汇总。

## Impact

- **后端**：`services/dm.py`、`api/v1/dms.py`、`tests/test_dm.py`。
- **验证**：pytest、ruff。
