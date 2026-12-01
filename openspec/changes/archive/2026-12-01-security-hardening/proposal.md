# Proposal

## Why

商业上线需要基础安全响应头与注册/找回密码等高风险接口的滥用防护；当前只有登录限流，缺少统一安全头。

## What Changes

- 所有 HTTP 响应统一附加安全头：nosniff、DENY frame、no-referrer、Permissions-Policy、CSP、跨域策略文件拒绝；API 响应 `Cache-Control: no-store`。
- HTTPS（含反向代理 `X-Forwarded-Proto: https`）附加 HSTS。
- 新增注册、忘记密码、重置密码、验证邮件、支持工单的滑动窗口限流，阈值可配置。
- 保留登录限流；限流仍为单进程实现，生产多实例需 Redis。

**BREAKING**：无。新增响应头与限流，阈值保守。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-operations`：安全响应头与滥用防护。

## Impact

- **后端**：`main.py`、`config.py`、`auth.py`、`support.py`。
- **验证**：pytest、ruff。
