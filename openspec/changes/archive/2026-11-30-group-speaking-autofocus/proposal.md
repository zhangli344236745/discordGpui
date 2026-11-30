# Proposal

## Why

群通话参与者列表看不出谁正在发言；多人共享屏幕时，新共享出现后仍需手动在宫格中寻找并点击，容易错过内容。

## What Changes

- 参与者列表按 `active_speakers` 高亮正在发言的成员（背景与主文字色）。
- 群通话中首次收到远端屏幕共享帧且当前无聚焦时，自动聚焦该共享画面。
- 用户手动还原后，同一路共享不会再次自动聚焦（仅在首帧触发）。

**BREAKING**：无。纯客户端展示行为。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：群通话发言高亮与共享自动聚焦。

## Impact

- **客户端**：`app.rs`、`ui/chat/group_call_panel.rs`。
- **验证**：cargo test、client-e2e。
