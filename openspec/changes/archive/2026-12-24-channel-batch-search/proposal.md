# Proposal

## Why

频道权限覆盖面板的批量应用频道列表会列出整个服务器的频道，频道较多时无法快速勾选目标频道。

## What Changes

- 批量应用频道列表上方新增「搜索频道」输入框，按频道名称不区分大小写过滤。
- 无匹配时显示「没有匹配的频道。」；勾选与批量应用仍按频道名生效。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：频道批量权限应用频道搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/channel_permissions.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
