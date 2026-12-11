# Proposal

## Why

用户设置分类较多，桌面端窗口较小时需要滚动查找；缺少快速定位入口。

## What Changes

- 用户设置左侧新增搜索框。
- 按当前语言分类名过滤。
- 无匹配显示「没有匹配的设置」。
- 搜索不影响当前已打开分类。
- 复用服务器设置搜索文案。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：用户设置搜索。

## Impact

- **客户端**：`app.rs`、`ui/settings/sidebar.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
