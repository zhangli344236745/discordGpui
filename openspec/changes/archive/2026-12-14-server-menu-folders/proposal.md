# Proposal

## Why

服务器文件夹目前只能在用户设置里管理；日常切换服务器归属需要离开当前上下文，服务器菜单缺少快捷入口。

## What Changes

- 服务器下拉菜单新增「服务器文件夹」快捷区。
- 展示「未分组」与全部文件夹芯片，当前所属文件夹高亮。
- 点击芯片立即移动当前服务器；「未分组」把服务器移出文件夹。
- 没有文件夹时显示创建提示。
- 同步失败在菜单内提示并回滚。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器菜单文件夹快捷切换。

## Impact

- **客户端**：`ui/server_menu.rs`、`app.rs`、`i18n.rs`。
- **服务端**：无变更（复用文件夹 PATCH）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
