# Proposal

## Why

后端已有邮箱验证、忘记密码与重置密码接口，但客户端完全没有入口：用户注册后无法验证邮箱，忘记密码也无法自助恢复，这是商业产品账号生命周期的硬缺口。

## What Changes

- 登录页新增「忘记密码」：填写邮箱发送重置码，输入重置码与至少 8 位新密码完成重置，成功后回到登录。
- 账户设置显示邮箱验证状态；未验证可发送验证邮件，并输入邮件中的验证码完成验证。
- 修改邮箱后本地状态立即变为未验证。
- 重置/验证失败显示明确错误；重置成功旧会话由服务端统一失效。

**BREAKING**：无。复用现有认证接口。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-identity`：客户端账号找回与邮箱验证闭环。

## Impact

- **客户端**：`net/api.rs`、`app.rs`、`ui/login.rs`、`ui/settings/pages.rs`。
- **后端**：无新增接口。
- **验证**：pytest、cargo test、build-voice、client-e2e。
