# Proposal

## Why

资料卡只显示成员的主角色，拥有多个角色的成员信息不完整；管理员难以确认实际角色组合。

## What Changes

- 成员模型保存全部角色名（服务端 role_ids 解析）。
- 资料卡以 Chip 列表展示全部角色。
- 无角色时回退「成员」。
- 旧快照缺少字段时角色列表为空，不影响兼容。
- 补充持久化/水合测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：资料卡全部角色展示。

## Impact

- **客户端**：`data/models.rs`、`data/persist.rs`、`data/seed.rs`、`net/hydrate.rs`、`app.rs`、`ui/profile_card.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
