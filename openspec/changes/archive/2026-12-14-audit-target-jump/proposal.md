# Proposal

## Why

审计目标现在只能筛选，不能直接跳到对应角色、成员或频道；排查仍需手动导航。

## What Changes

- 审计目标旁新增「打开」。
- 角色 → 服务器设置角色页并选中角色。
- 成员 → 服务器设置成员页并按名称搜索。
- 频道 → 关闭设置并切换到频道。
- 无法解析时回退为目标筛选。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：审计目标跳转。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
