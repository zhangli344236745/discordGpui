# Proposal

## Why

通话记录面板支持时间范围和搜索，但无法按通话结果（已接通/未接来电/已拒绝/已取消）筛选，导出 CSV 也只能按时间和搜索过滤。

## What Changes

- 新增通话结果筛选枚举 `CallOutcomeFilter`（全部/已接通/未接来电/已拒绝/已取消）与匹配纯函数。
- 通话记录面板在时间范围 chips 下新增结果筛选 chip 行；`call_history_visible` 同时应用结果筛选，搜索与 CSV 导出复用过滤结果。
- 补充结果筛选中英文文案、纯函数测试与 OpenSpec/roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：通话记录按结果筛选。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/call_history_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
