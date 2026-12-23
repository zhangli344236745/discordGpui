# Proposal

## Why

用户设置「支持与状态」页的「我的工单」只能逐条浏览，提交记录较多时无法快速定位某张工单。

## What Changes

- 「我的工单」列表上方新增「搜索工单」输入框，按主题或正文不区分大小写过滤。
- 无匹配时显示「没有匹配的工单。」；清空后恢复显示全部工单。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-operations`：我的工单列表关键词搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
