# Proposal

## Why

服务器权限页顶部按角色展示的权限标签会列出全部角色，角色较多时无法快速找到要配置权限的角色。

## What Changes

- 权限页「选择角色」区新增「搜索角色」输入框，复用角色名称匹配规则不区分大小写过滤角色标签。
- 无匹配时显示「没有匹配的角色。」；点击标签切换权限角色仍作用于对应角色。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：权限页角色标签搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
