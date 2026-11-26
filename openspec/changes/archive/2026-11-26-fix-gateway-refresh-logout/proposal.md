# Proposal

## Why

联调时重启后端，四个客户端全部被登出，`session*.json` 被删除。根因是 Gateway 鉴权失败后的
`refresh_for_gateway`：只要刷新 token 失败（包括网络错误、超时、5xx）就调用 `logout()`，
把本地登录态清掉。

## What Changes

- 刷新失败时只有明确的 `401` / `Forbidden` 才登出。
- 网络错误、超时、5xx、解码错误保留本地会话，只在界面提示「实时连接暂不可用」。
- 增加纯函数 `should_logout_on_refresh_error` 与单测，固定判定规则。

**BREAKING**：无。行为更保守。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充「网络波动不得清除登录态」。

## Impact

- **代码**：`src/app.rs`。
- **验证**：`cargo test` 新增 401/403/网络/超时判定单测；`client-e2e.sh` 不回归。
