# Proposal

## Why

资料卡角色 Chip 统一灰色，无法区分角色身份与图标；与成员列表、角色设置中的颜色不一致。

## What Changes

- 角色 Chip 使用角色定义颜色。
- 角色有图标时显示「图标 + 名称」。
- 找不到角色定义时使用默认次要色与纯名称。
- 不新增接口与状态。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：资料卡角色样式。

## Impact

- **客户端**：`ui/profile_card.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
