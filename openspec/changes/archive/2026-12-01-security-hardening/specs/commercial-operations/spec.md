# Spec Delta

## ADDED Requirements

### Requirement: 基础安全响应头

所有 HTTP 响应 MUST 包含 nosniff、禁止 iframe、no-referrer、Permissions-Policy 与 CSP；API 响应 MUST 禁止缓存。

#### Scenario: API 响应

- **WHEN** 客户端请求 `/api/v1/health`
- **THEN** 返回 nosniff、DENY、no-referrer、CSP 与 `Cache-Control: no-store`

#### Scenario: HTTPS

- **WHEN** 请求经 HTTPS 或 `X-Forwarded-Proto: https` 到达
- **THEN** 响应包含 HSTS

#### Scenario: HTTP 开发

- **WHEN** 本机 HTTP 开发请求
- **THEN** 不添加 HSTS，避免锁死浏览器

### Requirement: 高风险接口滥用防护

注册、忘记密码、重置密码、验证邮件与支持工单 MUST 按滑动窗口限流，超限返回 429 与 Retry-After。

#### Scenario: 注册刷号

- **WHEN** 同一 IP 超过注册阈值
- **THEN** 返回 429，后续请求在窗口结束前被拒绝

#### Scenario: 找回密码刷邮件

- **WHEN** 同一 IP 超过找回阈值
- **THEN** 返回 429，不发送邮件

#### Scenario: 工单刷屏

- **WHEN** 同一用户超过工单阈值
- **THEN** 返回 429

#### Scenario: 阈值可配置

- **WHEN** 运维调整配置
- **THEN** 限流按新阈值生效，无需改代码
