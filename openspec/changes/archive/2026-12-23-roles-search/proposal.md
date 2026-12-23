# Proposal

## Why

服务器角色页左侧角色列表只能逐条浏览，角色较多时无法按名称快速定位要编辑的角色。

## What Changes

- 角色列表上方新增「搜索角色」输入框，按角色名称不区分大小写过滤。
- 无匹配时显示「没有匹配的角色。」；选择、上移/下移与拖拽仍按原索引作用于对应角色。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：角色列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
