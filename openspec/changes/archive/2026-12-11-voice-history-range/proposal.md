# Proposal

## Why

语音记录面板固定展示最近记录，无法只看今天或近 7 天；排查近期语音使用时不方便。

## What Changes

- 语音记录新增「全部 / 今天 / 7 天 / 30 天」筛选。
- 导出跟随当前时间范围。
- 当前会话进行中记录不受时间筛选影响。
- 补充中英文标签复用。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：语音记录时间筛选。

## Impact

- **客户端**：`app.rs`、`ui/voice_history_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
