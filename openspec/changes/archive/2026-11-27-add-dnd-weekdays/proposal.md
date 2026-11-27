# Proposal

## Why

免打扰目前对所有日期生效；用户往往只想在工作日或周末启用，夜间时段在休息日可能反而需要保留提醒。

## What Changes

- 免打扰新增「生效日期」7 个 chips（周一…周日）。
- `dnd_days` 位掩码持久化：bit0=周一 … bit6=周日，默认每天。
- 只有日期命中且时间命中时才抑制消息提示音。
- 状态显示日期摘要：每天 / 工作日 / 周末 / 周一 · 周三…
- 未选择任何日期时显示「未选日期」，不会生效；重新选择日期自动启用。
- 旧偏好没有 `dnd_days` 时默认每天，保持原行为。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `search-and-notifications`：补充免打扰按星期生效。

## Impact

- **代码**：`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`、`README.md`。
- **验证**：`cargo test` 新增星期掩码单测；`client-e2e.sh` 不回归。
