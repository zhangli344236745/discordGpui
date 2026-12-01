# Design

## Context

语音频道已有 LiveKit token、参与者投影与客户端语音房间；频道类型已有 text/voice/forum；创建频道目前固定文字。

## Goals / Non-Goals

**Goals：** Stage 可创建、开始、加入、申请/允许发言、结束；听众默认闭麦。

**Non-Goals：** 举手排队顺序、录音/转写、观众上限、跨服务器 Stage、服务端强制静音轨道。

## Decisions

- **频道类型**：`channels.kind="stage"`；创建接口校验扩展。
- **模型**：`stage_instances` 与 `stage_members(role=speaker/audience/requested)`。
- **接口**：开始需 MANAGE_CHANNELS；加入/申请任意可见成员；允许发言需 MANAGE_CHANNELS；结束需发起人或 MANAGE_CHANNELS。
- **广播**：`STAGE_UPDATE` 携带完整 Stage 状态；结束时 state=ended。
- **语音**：`/voice/join` 接受 stage；客户端加入 Stage 时闭麦，成为 speaker 时开麦。
- **客户端**：Stage 页面替代聊天区；显示主题、发言者、申请、听众与操作。
- **创建**：创建频道弹层增加四种类型 chip。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 听众开麦 | 加入时自动 SetMic(false)；发言者事件再开麦 |
| 状态丢失 | 打开页面 GET 校准；STAGE_UPDATE 更新 |
| 主持人离线 | 管理员仍可结束/管理 |
| LiveKit 强静音 | 本期为协作式，后续接 RoomService |
