# Proposal

## Why

置顶消息面板只能滚动查看当前会话的全部置顶消息，置顶较多时无法按作者或正文快速定位。

## What Changes

- 置顶消息面板新增「搜索置顶消息」输入框，按作者或正文不区分大小写过滤，忽略首尾空白。
- 无匹配时显示「没有匹配的置顶消息」；取消置顶仍作用于原消息，不受过滤影响。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：置顶消息面板关键词搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/pinned_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
