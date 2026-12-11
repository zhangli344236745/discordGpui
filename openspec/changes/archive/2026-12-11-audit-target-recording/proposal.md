# Proposal

## Why

审计日志的 `target` 一直为空，无法关联成员、角色或频道；后续按目标筛选与追责缺少数据。

## What Changes

- 角色创建/更新/删除、批量授予/移除、自我角色领取写入角色 ID。
- 成员昵称、禁言、踢出、封禁、解封写入成员 ID。
- 客户端审计条目保存 target，搜索包含 target。
- 补自我角色审计 target 测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：审计目标记录。
- `client-platform`：审计 target 保存与搜索。

## Impact

- **服务端**：`api/v1/members.py`、`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`data/models.rs`、`net/hydrate.rs`、`app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
