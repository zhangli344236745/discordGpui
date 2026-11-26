# Tasks

## 1. 修复

- [x] 1.1 只对 401/403 登出
- [x] 1.2 网络/超时/5xx 保留会话并提示
- [x] 1.3 `should_logout_on_refresh_error` 单测

## 2. 验证

- [x] 2.1 `cargo test` 通过
- [x] 2.2 `client-e2e.sh` 13 项不回归
- [x] 2.3 `openspec validate fix-gateway-refresh-logout --strict` 通过
