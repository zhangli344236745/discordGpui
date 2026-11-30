# Design

## Context

群通话采用「发起即 active、成员主动加入」，服务端此前无邀请状态。来电完全由客户端根据 `GROUP_CALL_START` 展示，忽略仅本地清除。

## Goals / Non-Goals

**Goals：** 邀请可追踪；45 秒未响应自动收起；发起人可见拒绝/未接听。

**Non-Goals：** 逐用户振铃（服务端 ringing 状态）、重复提醒、邀请历史持久化到通话结束后、按邀请状态自动结束通话。

## Decisions

- **模型**：`group_call_invites(call_id, user_id, state, created_at, responded_at)`，主键 `(call_id, user_id)`；状态 `pending` / `accepted` / `declined` / `timeout`。
- **创建**：发起通话时为除发起人外的群成员插入 pending；重复发起已存在的 active 通话不重建。
- **响应**：加入接口将 pending 置 accepted；新增 decline 接口只把 pending 改为 declined/timeout，已 accepted 不覆盖。
- **广播**：邀请状态变化复用 `GROUP_CALL_UPDATE`，payload 增加 `invites`。
- **超时**：客户端本地倒计时 45 秒，归零后自动关闭并提交 `timeout`；服务端不主动计时，避免后台任务与多端重复。
- **兼容**：`invites` 缺省为空数组；旧客户端忽略该字段。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 客户端未运行导致邀请一直 pending | 通话结束即失效；发起人看到「待响应」不代表在线 |
| 多端同时响应 | 服务端只接受 pending 的首次变更 |
| 忽略后仍可加入 | 允许，加入会把状态改为 accepted |
| 时钟/后台休眠 | 倒计时基于每秒 tick，休眠恢复后继续递减，不影响服务端 |
