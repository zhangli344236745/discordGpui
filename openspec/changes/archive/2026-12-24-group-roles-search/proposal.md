# Proposal

## Why

群组信息面板的自定义角色列表只能逐条浏览，自定义角色较多时无法按名称快速定位要配置权限或删除的角色。

## What Changes

- 群组信息自定义角色列表上方新增「搜索角色」输入框，复用角色名称匹配规则不区分大小写过滤。
- 无匹配时显示「没有匹配的角色。」；角色权限按钮与删除仍按角色 ID 生效。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `group-dm`：群组自定义角色列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/group_info.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
