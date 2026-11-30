# Design

## Context

`VOICE_STATE_UPDATE` 已携带参与者 `user_id/mic`。客户端此前只重建参与者列表，不处理自己的 `mic`。管理员治理接口通过 RoomService 静音轨道后广播该事件。

## Goals / Non-Goals

**Goals：** 被静音端 UI 与引擎立即一致。

**Non-Goals：** 自动恢复开麦、服务器静音持久化、强制摄像头/共享关闭同步。

## Decisions

- 遍历参与者时用 `remote.me_id` 匹配自己，记录 `self_mic`。
- 仅当 `self_mic == Some(false)` 且 `mic_on` 为 true 时，置 false 并发送 `SetMic(false)`。
- 服务端 `mic=true`（例如管理员取消静音）不自动开麦，避免隐私问题。
- 不调用 `sync_voice_state`，避免把本地状态反向覆盖服务端治理结果。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 自己主动闭麦时事件回显 | 条件仅从开→关，已是关时无操作 |
| 管理员取消静音后仍闭麦 | 有意为之，需用户手动恢复 |
| me_id 未加载 | 跳过，不影响列表 |
