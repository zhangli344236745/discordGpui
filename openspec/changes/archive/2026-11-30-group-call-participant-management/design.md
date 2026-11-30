# Design

## Context

群通话模型已有 `group_call_participants`（call_id, user_id, joined_at, left_at）。通话状态通过 `GROUP_CALL_UPDATE` 广播参与者列表，客户端浮窗已有控制栏与视频宫格。

## Goals / Non-Goals

**Goals：** 发起人/群主可静音或移出参与者；被移出者立即断开；视频宫格可分页与聚焦。

**Non-Goals：** 服务端强制停止被静音者的音频推流（LiveKit 服务端静音需 Admin API，本轮仅状态同步 + 客户端自动关麦）、角色分级（管理员）授权、禁言时长、通话录制。

## Decisions

- **存储**：`group_call_participants.muted BOOLEAN NOT NULL DEFAULT false`，Alembic 迁移 `j1e2f3a4b5c6`。
- **权限**：静音/移出仅通话发起人或群主；其他成员返回 404（与结束通话一致，不泄露通话存在性）。
- **静音语义**：服务端记录并广播 `muted`；被静音客户端收到 UPDATE 后自动 `SetMic(false)`，并在浮窗显示「已静音」。对方仍可自行重新开麦，属协作式静音。
- **移出**：置 `left_at`，向该用户单播 `GROUP_CALL_KICKED`；若无人剩余则结束通话并广播 END，否则广播 UPDATE。
- **宫格**：按 4 路分页，`group_call_page` 本地保存；点击任一格 `toggle_video_focus` 聚焦，再次点击还原；被聚焦画面消失时自动回退。
- **清理**：离开/结束群通话时重置分页与聚焦。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 静音非强制 | 文档明确协作式；后续可接 LiveKit Admin API |
| 被移出者网络断线未收到事件 | 重新加入需重新请求 token，服务端 `left_at` 已置位，需要重新 join |
| 分页与聚焦状态错位 | 每帧按当前 tiles 重新计算页数并 clamp |
| 事件风暴 | 静音/移出复用现有 UPDATE 广播，无新增订阅 |
