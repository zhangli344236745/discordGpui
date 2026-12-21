# Proposal

## Why

通话记录目前固定按发起时间倒序，无法按通话时长找出最长通话；导出顺序也固定。

## What Changes

- 新增通话记录排序枚举 `CallHistorySort`（最新在前 / 最长通话）与纯函数。
- 通话记录面板新增排序 chips；列表与 CSV 导出使用当前排序和筛选结果。
- 补充中英文文案、纯函数测试、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：通话记录按发起时间或通话时长排序。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/call_history_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
