# Proposal

## Why

SLA 与运营看板只能在客户端查看，周报和对外汇报仍需要手工截图整理。

## What Changes

- 支持页「可用率 / SLA」新增导出 CSV 与复制 Markdown 周报。
- 运营看板新增导出 CSV，包含指标、每日趋势与 Top 服务器。
- 导出直接使用已加载数据，生成到剪贴板。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-operations`：SLA 与运营数据导出。

## Impact

- **服务端**：无接口变化。
- **客户端**：`app.rs`、`ui/settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。
