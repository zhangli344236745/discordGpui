# Design

## Context

`handle_net_event` 在 Gateway 4001 时刷新 token；刷新失败后没有后续动作。GPUI 提供
`cx.background_executor().timer(delay).await`，可在 UI 事件循环里安全等待，不需要额外线程/tokio。

## Goals / Non-Goals

**Goals：** 网络/服务端恢复后自动重建 Gateway；不丢登录态；重试不重叠。

**Non-Goals：** 手动重连按钮、指数抖动、按错误类型区分上限。

## Decisions

- `gateway_retry_attempt` 与 `gateway_retry_scheduled`：
  - `schedule_gateway_retry` 只在未排队时启动一次；
  - 延迟函数 `2^min(attempt,5)` 秒并封顶 30；
  - 任务醒来后清 `scheduled`，若仍为 Ready 则调用 `refresh_for_gateway`。
- `refresh_for_gateway` 增加 Ready 守卫；成功/401/403 都重置计数，失败继续退避。
- `Connected` 事件重置计数，说明连接已恢复。
- 登出时清零，避免残留任务影响下个账号。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 服务端长期不可用导致每 30 秒一次请求 | 频率低、请求量小；恢复后立即停止 |
| 重试任务与手动刷新并发 | `gateway_retry_scheduled` 防重；刷新成功会重置 |
| 登出后任务仍醒来 | 醒来先检查 `auth_status == Ready` |
