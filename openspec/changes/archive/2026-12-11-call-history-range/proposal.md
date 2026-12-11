# Proposal

## Why

通话记录面板固定展示最近 30 条，无法只看今天或近 7 天；排查近期通话时噪声较多。

## What Changes

- 通话记录新增「全部 / 今天 / 7 天 / 30 天」筛选。
- 导出跟随当前时间范围。
- 空筛选显示原有空状态。
- 补充中英文标签。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：通话记录时间筛选。

## Impact

- **客户端**：`app.rs`、`ui/call_history_panel.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
