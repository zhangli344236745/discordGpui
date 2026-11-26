# Spec Delta

## ADDED Requirements

### Requirement: Bot/Webhook 消息标识与快捷回应

客户端 SHALL 区分机器人 / Webhook 消息与普通用户消息，并允许用户不打开表情选择器就回应这类消息。

#### Scenario: 显示 BOT 徽标

- **WHEN** 消息的 `author.bot` 为 true
- **THEN** 作者名旁显示「BOT」徽标；普通用户消息不显示

#### Scenario: 显示 Webhook 名称

- **WHEN** 消息 `payload.webhook_name` 非空
- **THEN** 作者行显示「via 名称」，便于确认推送来源

#### Scenario: 一键回应

- **WHEN** 用户点击 Bot 消息下方的 👍 / 🎉 / 👀
- **THEN** 立即新增该回应并上报服务端；再次点击同一表情则取消

#### Scenario: 失败提示

- **WHEN** 快捷回应请求失败
- **THEN** 客户端显示错误提示，其他消息与已有回应不受影响
