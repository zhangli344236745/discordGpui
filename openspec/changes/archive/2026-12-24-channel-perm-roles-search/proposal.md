# Proposal

## Why

频道权限覆盖面板左侧按角色列出全部服务器角色，角色较多时无法快速找到要配置覆盖的角色。

## What Changes

- 频道覆盖面板角色列表上方新增「搜索角色」输入框，复用角色名称匹配规则不区分大小写过滤。
- 无匹配时显示「没有匹配的角色。」；点击角色仍切换到对应角色的频道覆盖。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：频道权限覆盖角色列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/channel_permissions.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
