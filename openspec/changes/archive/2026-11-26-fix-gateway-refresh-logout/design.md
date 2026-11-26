# Design

## Context

`handle_net_event` 在 Gateway 4001 时调用 `refresh_for_gateway`。该函数负责刷新 access token
并重启 Gateway；任何失败都会 `logout()`，导致 session 文件被删除。

## Goals / Non-Goals

**Goals：** 断网/重启后端不丢登录态；只有 token 真失效才重新登录。

**Non-Goals：** 自动定时重连、离线队列、刷新重试次数策略。

## Decisions

- 判定函数：
  ```rust
  fn should_logout_on_refresh_error(error: &NetError) -> bool {
      error.is_unauthorized() || error.kind == NetErrorKind::Forbidden
  }
  ```
- 刷新成功 → 重启 Gateway。
- 401/403 → 保持原行为，清会话回登录页。
- 其它错误 → 保留会话，顶部提示「实时连接暂不可用：…」；后续用户操作仍可触发 REST 刷新。
- 不使用 sleep/轮询，避免在 UI 主线程引入定时器。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 服务端长时间不可达，Gateway 不自动恢复 | 保留会话，用户恢复网络后可继续操作；后续可加退避重连 |
| 403 可能是临时风控 | 与 401 一致按鉴权失败处理，避免反复请求 |
| 提示条可能重复 | 复用 automod_notice，只显示一条 |
