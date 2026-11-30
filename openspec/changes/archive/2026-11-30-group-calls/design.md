# Design

## Context

1:1 私信通话使用 `CallSession`（caller/callee、ringing/active）与 DM 房间。群通话是多参与者、
无振铃确认的会议室模型，因此使用独立表与 active 状态。

## Goals / Non-Goals

**Goals：** 发起/加入/离开/结束群通话；成员看到状态与人数；复用 LiveKit 语音引擎。

**Non-Goals：** 振铃/来电弹窗、通话邀请、管理员静音、录制、屏幕共享专属 UI。

## Decisions

- **模型**：`group_calls`（kind/state/started_by）+ `group_call_participants`（joined_at/left_at）。
  每个群同时最多一个 active 通话。
- **发起即 active**：不做 ringing；成员看到状态后自行加入，减少多端振铃复杂度。
- **加入幂等**：同一用户重复 join 复用记录并清空 left_at。
- **离开**：标记 left_at；若无 active 参与者则结束通话并广播 END。
- **结束权限**：发起人或群主。
- **房间与 token**：`group-call:{call_id}`，使用现有 `livekit_token.build_token`。
- **事件**：通过 user scope 直接广播 call payload（含参与者），客户端只在当前群处理。
- **客户端引擎**：发起/加入前调用 `leave_voice` 释放其它语音；结束后发送 Disconnect 并清空句柄。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 多端同时发起 | 服务端复用 active 通话，后来者加入 |
| 参与者残留 | leave 标记时间；空通话自动结束 |
| 事件丢失 | 打开群时 GET 校准当前通话 |
| 与服务器语音冲突 | 发起/加入前释放现有语音引擎 |
| 无 ringing | 成员需主动加入；后续可加邀请/振铃 |
