# Design

## Context

`ops` 中间件处理 request id/trace/metrics；CORS 已配置；认证有登录 IP 限流与审计；支持工单无频率限制。

## Goals / Non-Goals

**Goals：** 统一安全头；高风险接口有基础防刷；阈值可运维调整。

**Non-Goals：** WAF、验证码、分布式限流、IP 信誉库。

## Decisions

- **安全头**：中间件统一 setdefault，不覆盖业务自定义值。
- **CSP**：API 响应使用 `default-src 'none'; frame-ancestors 'none'; base-uri 'none'`。
- **缓存**：`/api/v1` 默认 no-store，避免代理缓存认证数据。
- **HSTS**：仅在直连 HTTPS 或信任的 `X-Forwarded-Proto=https` 时添加。
- **限流**：新增注册（20/小时/IP）、忘记/重置（5/15 分钟/IP）、验证邮件（10/15 分钟）、支持工单（5/小时/用户）。
- **兼容**：沿用 `ratelimit.check` 与 429 信封。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 共享出口 IP 被误限 | 注册阈值 20/小时；可配置 |
| HSTS 在 HTTP 开发环境 | 仅 HTTPS/代理头触发 |
| CSP 影响未来 Web | 当前为 API/静态媒体；Web 客户端上线前再扩展 |
| 单进程限流 | 已在运维文档标注，多实例需 Redis |
