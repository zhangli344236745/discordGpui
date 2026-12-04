# Proposal

## Why

安装应用时虽然记录了授予权限，但 Bot 令牌实际仍只按服务器角色鉴权，开发者声明的权限清单没有运行时约束，等于安装授权不可信。

## What Changes

- Bot 请求在发送消息时执行安装级校验：
  - 令牌只能用于安装它的服务器；
  - 必须拥有 `SEND_MESSAGES`；
  - 带附件或语音消息时必须有 `ATTACH_FILES`。
- 轮换安装令牌时继承原令牌权限。
- 旧令牌 `permissions=NULL` 保持历史行为，不做安装级限制；新安装写入明确权限列表。
- 权限不足返回 403，跨服务器返回 404，避免枚举。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：安装权限运行时校验。

## Impact

- **服务端**：`deps.py`、`api/v1/messages.py`、`api/v1/bots.py`、`services/scheduled_messages.py`、pytest。
- **客户端**：无接口变化，无需改动。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
