# Proposal

## Why

定时消息目前只有四个固定预设（10 分钟、1 小时、明天、3 天）。社区运营常需要「2 小时后」「5 天后」等非预设时间，只能拆成多次操作或手动等待。

## What Changes

- 定时消息弹层新增「自定义延迟」输入：接受 1–43200 分钟。
- 输入合法后走现有创建流程；非法输入给出范围提示。
- 创建成功后清空自定义输入。
- 不改变后端协议，`send_at` 仍为 Unix 秒。

**BREAKING**：无。仅客户端交互增强。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `scheduled-messages`：自定义延迟。

## Impact

- **客户端**：`data/schedule.rs`、`app.rs`、`ui/chat/schedule_dialog.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
