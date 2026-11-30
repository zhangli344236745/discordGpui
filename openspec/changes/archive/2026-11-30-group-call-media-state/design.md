# Design

## Context

`group_call_participants` 已有 `muted`（管理员静音）。麦克风、摄像头、屏幕共享此前只存在于 LiveKit 轨道和本端 UI，服务端与参与者列表不可见。

## Goals / Non-Goals

**Goals：** 参与者列表能反映闭麦/摄像头/共享状态；本端切换实时同步；加入后状态立即校准。

**Non-Goals：** 服务端强制关闭轨道（仍由客户端执行）、按状态过滤参与者、历史状态、共享缩略图。

## Decisions

- **字段**：`mic_on BOOLEAN DEFAULT true`、`camera_on DEFAULT false`、`screen_on DEFAULT false`；与 `muted` 独立，管理员静音优先展示。
- **接口**：`PATCH /group-dms/{id}/call/state` 仅允许当前 active 参与者；未加入返回 404。
- **广播**：复用 `GROUP_CALL_UPDATE`，不新增事件。
- **同步时机**：`toggle_mic`、群通话摄像头、共享开始/停止/暂停/恢复，以及发起/加入成功后。
- **展示**：闭麦显示红色 MicOff；摄像头显示 Video；共享显示 ScreenShare + 「共享中」；管理员静音仍显示红色图标。
- **兼容**：DTO 缺省 `mic_on=true`，旧快照/旧服务端不误判为闭麦。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 每次切换都广播 | 状态变更频率低，复用 UPDATE 成本可接受 |
| 客户端崩溃后状态残留 | 离开/被移出后参与者不可见；重新加入会立即上报 |
| 管理员静音与本端闭麦混淆 | `muted` 单独保留，列表优先展示管理员静音 |
