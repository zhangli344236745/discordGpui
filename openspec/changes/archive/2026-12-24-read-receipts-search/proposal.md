# Proposal

## Why

已读回执详情浮层只能逐条滚动查看读者，读者较多时无法按名称快速确认某人是否已读。

## What Changes

- 已读回执浮层新增「搜索已读读者」输入框，按读者名称不区分大小写过滤。
- 无匹配时显示「没有匹配的读者。」；头部仍显示读者总数。
- 新增匹配纯函数与测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-realtime`：已读回执读者搜索。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/read_receipts.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
