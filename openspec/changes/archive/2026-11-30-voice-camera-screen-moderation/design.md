# Design

## Context

治理接口已支持权限校验与 RoomService；`camera_off`/`screen_off` 仅能修改投影表，无法通过 RoomService 直接撤销发布。客户端此前只处理自己的 `mic` 变化。

## Goals / Non-Goals

**Goals：** 管理员可关闭他人摄像头/共享；被治理端立即停止采集；普通状态事件不被误判为治理。

**Non-Goals：** 服务端强制撤销轨道（LiveKit RoomService 无对应接口）、摄像头/共享开启审批、治理审计日志。

## Decisions

- **事件标记**：治理广播附带 `moderated`，普通 `PUT /voice/{room}/me` 不携带，避免回声把刚开启的媒体关掉。
- **动作**：`camera_off` / `screen_off` 更新投影 `camera=false` / `screen=false` 并广播。
- **本端处理**：仅当 `moderated.user_id == me_id` 时应用；摄像头发送 `SetCamera(false)`，共享调用 `stop_screen_share`，移出调用 `leave_voice`。
- **UI**：有权限时摄像头/共享状态图标可点击，悬停变红；无权限保持纯展示。
- **乐观更新**：管理员点击后先在列表置 false，失败再刷新校准。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 客户端不配合 | 只能协作式关闭；后续可评估服务端撤轨 |
| 事件丢失 | 失败路径与 READY/重连刷新参与者 |
| 误关本地媒体 | 仅处理带 `moderated` 的事件 |
| 管理员误点 | 图标悬停变红，明确为关闭动作 |
