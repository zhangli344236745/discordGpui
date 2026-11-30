# Proposal

## Why

`GET /group-dms` 对每个群逐个调用 `_summary`：成员、未读、最后消息各查一次。群列表最多 100 个，打开应用会产生数百次 SQL。

## What Changes

- 群列表改为批量汇总：成员与用户一次、未读数一次分组聚合、最后消息一次子查询。
- 单群详情复用同一批量实现，保证字段一致。
- 新增回归测试：6 个群的列表 SELECT 次数不超过 10。

**BREAKING**：无。响应结构不变。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `group-dm`：群组列表批量汇总。

## Impact

- **后端**：`api/v1/group_dms.py`、`tests/test_group_dm.py`。
- **验证**：pytest、ruff。
