# Proposal

## Why

群通话屏幕共享目前只有「开/停」：想临时遮挡内容只能停止并重新选目标；宫格中的画面也没有共享者标识，多人共享时分不清谁在共享什么。

## What Changes

- 屏幕共享支持暂停与恢复：暂停保留已选目标并停止发布，恢复无需重新选择。
- 暂停期间语音状态向服务端上报 `screen=false`，避免其他端误判仍在共享。
- 群通话控制栏在共享中显示「暂停」，暂停后显示「恢复」；「停止」仍彻底结束共享。
- 视频宫格与聚焦视图叠加「屏幕共享 · 参与者」/「摄像头 · 参与者」标识；聚焦视图提示点击还原。
- 有屏幕共享且未聚焦时，浮窗显示「屏幕共享：X · 聚焦」快捷入口。
- 关闭群通话摄像头时若仍在共享，同时停止共享，避免残留轨道。

**BREAKING**：无。复用现有 `SetScreen` / `SetScreenTarget` 指令，无新增协议。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：群通话屏幕共享暂停/恢复、共享者标识与聚焦入口。

## Impact

- **客户端**：`app.rs`、`ui/chat/group_call_panel.rs`。
- **验证**：cargo test、client-e2e。
