# Tasks

## 1. 重试状态

- [x] 1.1 `gateway_retry_attempt` / `gateway_retry_scheduled`
- [x] 1.2 `gateway_retry_delay_secs` 与单测
- [x] 1.3 `schedule_gateway_retry` 定时器任务

## 2. 接线

- [x] 2.1 刷新失败时排程重试
- [x] 2.2 成功/401/403/Connected 重置计数
- [x] 2.3 登出清理；Ready 守卫

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-gateway-retry --strict` 通过
