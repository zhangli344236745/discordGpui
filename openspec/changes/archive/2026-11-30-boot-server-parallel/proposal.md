# Proposal

## Why

首屏四个顶层请求已并发，但每个服务器的树、成员、角色、权限、邀请、活动、加成、欢迎、自动审核、审计与论坛仍串行拉取；多服务器账号启动时间随服务器数线性增长。

## What Changes

- `fetch_boot` 按服务器并发拉取整组启动数据，服务器之间并行、单服务器内部保持顺序。
- 必选请求失败仍返回错误；可选配置失败仍回退默认值。
- 汇总顺序与串行版本一致，水合逻辑不变。

**BREAKING**：无。仅请求调度变化。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `client-session-boot`：多服务器首屏并发。

## Impact

- **客户端**：`app.rs`。
- **验证**：cargo test、build-voice、client-e2e。
