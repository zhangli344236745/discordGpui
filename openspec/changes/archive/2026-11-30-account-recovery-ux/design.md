# Design

## Context

`/auth/password/forgot`、`/auth/password/reset`、`/auth/verify-email/send`、`/auth/verify-email` 已实现并有测试；登录页只有登录/注册，账户页没有邮箱状态。

## Goals / Non-Goals

**Goals：** 用户可自助找回密码；可完成邮箱验证；状态清晰。

**Non-Goals：** 邮件深链回调协议、验证码倒计时、密码强度计、SMTP 配置 UI。

## Decisions

- **登录模式**：新增 `LoginMode::Forgot`，同一卡片显示邮箱、重置码、新密码与「发送重置码 / 重置密码」。
- **请求**：发送成功统一提示「如果邮箱存在，重置码已发送」，避免枚举邮箱。
- **重置**：成功后切回登录模式并提示；服务端已撤销全部会话。
- **邮箱验证**：账户页展示已验证/未验证；发送按钮调用 send 接口；验证码输入后调用 verify 接口。
- **本地状态**：`MyProfile.email_verified` 由 `/me` 水合；保存新邮箱时置 false。
- **回车**：重置码/新密码/验证码输入框回车触发对应动作。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 用户收不到邮件 | 明确提示检查邮箱；SMTP 运维见 operations |
| 重置码泄露 | 一次性、有时效；重置后撤销全部会话 |
| 邮箱枚举 | 发送接口统一模糊提示 |
| 本地未验证状态过期 | 下次首屏同步以服务端为准 |
