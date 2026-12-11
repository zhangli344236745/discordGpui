# Proposal

## Why

用户设置与服务器设置分类都较多；切换多个分类后难以快速回到最近使用项。

## What Changes

- 记录最近访问的 4 个设置分类（去重、最新在前）。
- 用户设置与服务器设置侧栏在搜索框下方展示「最近访问」Chips。
- 点击 Chip 直接切换分类。
- 不持久化，重启后清空。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置最近访问分类。

## Impact

- **客户端**：`app.rs`、`ui/settings/sidebar.rs`、`ui/server_settings/sidebar.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
