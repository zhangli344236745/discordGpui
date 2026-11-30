# Proposal

## Why

频道语音参与者列表的静音/移出按钮此前只改本地列表（Demo 行为），没有调用服务端；管理员操作不会真正影响 LiveKit 轨道，其他成员也看不到变化。列表也没有摄像头与共享状态。

## What Changes

- 静音/取消静音调用 `PATCH /voice/{room}/participants/{identity}`，由服务端通过 LiveKit RoomService 执行，失败时回退投影表。
- 移出参与者调用同一接口的 `remove`，成功后参与者离开。
- 操作失败显示提示并自动重拉参与者，避免本地与服务端不一致。
- 列表展示摄像头、屏幕共享图标；仅服务端返回的真实参与者显示管理按钮，本地演示数据不再展示假操作。
- 客户端缓存 `user_id`、`camera`、`screen`，事件与加入响应同步更新。

**BREAKING**：无。复用既有服务端治理接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：频道语音参与者真实静音/移出与媒体状态展示。

## Impact

- **客户端**：`data/models.rs`、`net/api.rs`、`app.rs`、`ui/voice_room.rs`。
- **验证**：cargo test、client-e2e。
