# Design

## Context

私信通话状态保存在 `dm_call.screen_sharing`，并通过 `sync_dm_call_state` 写入 `/voice/set-state`。共享目标与暂停标记已由群/频道实现复用。

## Goals / Non-Goals

**Goals：** 私信通话与语音房间、群通话共享暂停语义一致；暂停不丢失目标。

**Non-Goals：** 私信通话多目标切换、暂停期间的静帧封面、共享权限审批。

## Decisions

- **暂停**：调用 `SetScreen(false)`，`screen_paused=true`，DM 的 `screen_sharing=false` 并立即同步。
- **恢复**：优先 `SetScreenTarget(last)`，无目标回退 `SetScreen(true)`；恢复后 `screen_sharing=true`。
- **停止判定**：`screen_sharing()` 纳入 `screen_paused`，共享按钮在暂停时仍走停止逻辑。
- **摄像头联动**：关闭摄像头且正在共享/暂停时调用 `stop_screen_share`，确保引擎取消发布。
- **清理**：挂断或收到 `CALL_END` 时重置暂停与目标。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 对方看到共享已停止 | 暂停同步 `screen=false` 是有意行为 |
| 恢复时目标窗口已关闭 | 引擎回报 `ScreenUnavailable`，用户可重新选择 |
| 三处共享状态混淆 | 统一使用 `screen_paused` + 各自 sharing 布尔 |
