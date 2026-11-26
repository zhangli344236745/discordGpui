# Spec Delta

## ADDED Requirements

### Requirement: Gateway 自动退避重连

客户端 SHALL 在 Gateway 刷新 token 因网络/服务端临时故障失败时自动退避重试，并在恢复后重建实时连接，且不得清除登录态。

#### Scenario: 首次失败

- **WHEN** 刷新失败（非 401/403）
- **THEN** 2 秒后自动重试，顶部提示「实时连接暂不可用，2 秒后重试」

#### Scenario: 连续失败

- **WHEN** 重试仍失败
- **THEN** 按 4/8/16/30 秒递增，之后固定 30 秒，不重叠发起请求

#### Scenario: 恢复

- **WHEN** 服务端恢复且刷新成功
- **THEN** 重建 Gateway 并接收实时事件；退避计数归零

#### Scenario: 鉴权失败

- **WHEN** 刷新返回 401/403
- **THEN** 停止重试并回到登录页

#### Scenario: 登出

- **WHEN** 用户主动登出时仍有重试排程
- **THEN** 清除计数；任务醒来后不再请求
