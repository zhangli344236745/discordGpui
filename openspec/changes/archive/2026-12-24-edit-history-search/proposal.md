# Proposal

## Why

编辑历史浮层只能逐条滚动查看旧版本，编辑次数较多时无法按正文内容快速定位某个版本。

## What Changes

- 编辑历史浮层新增「搜索编辑历史」输入框，按旧版本正文不区分大小写过滤。
- 无匹配时显示「没有匹配的版本。」；版本号仍保持原始版本序号。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-realtime`：编辑历史版本搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/edit_history.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
