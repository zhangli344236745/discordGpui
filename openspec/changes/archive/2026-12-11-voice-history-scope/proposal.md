# Proposal

## Why

语音记录面板只显示当前频道，无法回顾其它服务器/频道的语音活动；跨频道排查与统计不便。

## What Changes

- 新增「当前频道 / 全部频道」范围切换。
- 全部频道按加入时间倒序展示最近记录。
- 与时间范围筛选叠加；导出跟随范围。
- 进行中记录仍只显示当前频道。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：语音记录范围切换。

## Impact

- **客户端**：`app.rs`、`ui/voice_history_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
