# Proposal

## Why

群组通话面板的参与者管理列表会列出全部参与者，人数较多时无法按名称快速找到要静音或移出的成员。

## What Changes

- 群组通话参与者列表上方新增「搜索参与者」输入框，按参与者名称不区分大小写过滤。
- 无匹配时显示「没有匹配的参与者。」；静音、取消静音与移出仍按参与者 ID 生效。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `group-dm`：群组通话参与者列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/group_call_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
