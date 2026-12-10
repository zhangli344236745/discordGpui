# Proposal

## Why

入群相关设置分散在自动角色、欢迎频道与通知开关中，管理员难以一眼确认新人加入后的完整效果。

## What Changes

- 服务器设置概览新增「入群预览」摘要：
  - 自动角色名称；
  - 欢迎频道名称；
  - 是否通知所有者。
- 角色/频道未配置时显示「未配置」。
- 中英文摘要与词条。
- 不新增接口与迁移。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：入群设置组合预览。

## Impact

- **客户端**：`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
