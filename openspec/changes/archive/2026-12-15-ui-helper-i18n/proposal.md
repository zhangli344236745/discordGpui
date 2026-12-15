# Proposal

## Why

共享菜单与设置表单/按钮原先直接渲染传入的中文字面量；即使界面语言切到 English，右键菜单、频道菜单、成员菜单与账户表单仍显示中文。

## What Changes

- `menu_item` 接收静态文案并在内部统一翻译；新增 `menu_item_text` 供动态/用户内容使用。
- 成员菜单本地 `menu_item`、设置页 `form_field`（标签与提示）、`action_button` 在内部翻译。
- 补齐 52 条菜单与表单英文文案。
- 好友分组选择器改用 `menu_item_text`，保留分组名原文。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：共享菜单与表单控件英文文案。

## Impact

- **客户端**：`ui/widgets.rs`、`ui/member_menu.rs`、`ui/settings/pages.rs`、`ui/friend_group_menu.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`（含 English UI 检查）、`openspec validate --all --strict`。
