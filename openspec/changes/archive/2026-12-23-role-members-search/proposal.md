# Proposal

## Why

角色详情中的成员归属列表会列出全部服务器成员，成员较多时无法快速找到要加入/移除该角色的成员。

## What Changes

- 角色详情成员归属列表上方新增「搜索成员」输入框，按成员名称不区分大小写过滤。
- 无匹配时显示「没有匹配的成员。」；点击成员行加入/移除仍作用于对应成员。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：角色成员归属列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
