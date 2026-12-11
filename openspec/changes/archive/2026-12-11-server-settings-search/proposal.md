# Proposal

## Why

服务器设置分类已扩展到二十多个，管理员需要滚动查找；缺少快速定位入口。

## What Changes

- 服务器设置左侧新增搜索框。
- 按中文/英文分类名过滤。
- 无匹配显示「没有匹配的设置」。
- 搜索不影响当前已打开分类。
- 补充中英文文案。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器设置搜索。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/sidebar.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
