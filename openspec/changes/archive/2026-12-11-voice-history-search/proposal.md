# Proposal

## Why

语音记录支持全部频道后，记录较多，无法按服务器或频道名快速定位。

## What Changes

- 语音记录面板新增搜索框。
- 匹配服务器名与频道名，大小写不敏感。
- 与范围、时间筛选叠加；导出跟随结果。
- 补充中英文占位。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：语音记录搜索。

## Impact

- **客户端**：`app.rs`、`ui/voice_history_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
