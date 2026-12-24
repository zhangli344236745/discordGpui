# Proposal

## Why

群组信息面板的成员列表会列出全部群成员，成员较多时无法按名称快速找到要设置角色或移除的成员。

## What Changes

- 群组信息成员列表上方新增「搜索群成员」输入框，按成员名称不区分大小写过滤。
- 无匹配时显示「没有匹配的成员。」；设置角色、取消管理员与移除成员仍作用于对应成员。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `group-dm`：群组成员列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/group_info.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
