# Proposal

## Why

上一轮修复了「网络波动误登出」，但刷新失败后 Gateway 就停在断开状态，不会自动恢复；用户必须
重启客户端或手动触发才可能重连。

## What Changes

- 刷新失败（非 401/403）时安排退避重试：2s → 4s → 8s → 16s → 30s，之后固定 30s。
- 重试成功后重建 Gateway；收到 `Connected` 时重置退避计数。
- 重试期间顶部提示「实时连接暂不可用，N 秒后重试」。
- 登出/回到登录页时清除重试状态；重试任务触发时再次检查登录态，避免已登出后继续请求。

**BREAKING**：无。纯客户端连接恢复逻辑。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-client-resilience`：补充 Gateway 刷新失败后的自动退避重连。

## Impact

- **代码**：`src/app.rs`（重试状态、定时器、`Connected` 重置）、`README.md`。
- **验证**：`cargo test` 新增退避序列单测；`client-e2e.sh` 不回归。
