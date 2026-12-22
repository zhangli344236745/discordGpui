# Proposal

## Why

服务器设置的自动审核规则列表只能逐条浏览，规则较多时无法快速定位某条规则。

## What Changes

- 自动审核页左栏规则列表上方新增「搜索规则」输入框，按规则名称、描述或关键词不区分大小写过滤。
- 无匹配时显示「没有匹配的规则」；选择规则、启用/保存/删除等操作仍按规则名作用于原规则。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `moderation`：自动审核规则列表搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
