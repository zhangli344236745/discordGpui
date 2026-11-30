# Design

## Context

`resync_voice` 在网关 `READY` 时调用：若已在房间则 GET 参与者，否则重新 join。它此前不刷新治理权限。语音引擎有独立的 `Reconnected` 事件，只更新提示文案。

## Goals / Non-Goals

**Goals：** 两种重连都恢复参与者与权限；失败静默，下一次事件再校准。

**Non-Goals：** 语音网关事件补齐（LiveKit 自身负责）、离线队列、参与者列表增量 diff。

## Decisions

- `Reconnected` 直接调用 `resync_voice(cx)`，复用已加入/未加入分支。
- `resync_voice` 在参与者刷新成功后调用 `fetch_voice_permissions`。
- `READY` 与 gap 恢复路径不变，自动获得权限刷新。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 重连风暴导致重复请求 | 只有事件触发，无轮询 |
| 未加入房间时多一次 join | 保持原有补加入逻辑 |
| 权限接口失败 | 保持旧值，下一次 READY/重连再试 |
