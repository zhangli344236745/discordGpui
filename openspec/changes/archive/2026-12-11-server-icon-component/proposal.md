# Proposal

## Why

服务器图标在服务器栏、设置页、发现页、服务器菜单各自实现，样式与加载占位不一致，新增入口容易遗漏。

## What Changes

- 新增统一 `ui::server_icon` 组件：
  - 有图片显示图片；
  - 加载中/无图显示首字符徽标；
  - 统一圆角、裁切与字号。
- 替换服务器栏、设置概览、设置页头、发现页、服务器菜单中的重复实现。
- 服务器菜单头新增图标。
- 不新增接口或状态。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：统一服务器图标组件。

## Impact

- **客户端**：`ui/widgets.rs`、`ui/mod.rs`、`ui/server_rail.rs`、`ui/server_settings/*`、`ui/discover.rs`、`ui/server_menu.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
