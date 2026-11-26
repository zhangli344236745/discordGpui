# Proposal

## Why

Webhook / Bot 消息在客户端和普通用户消息长得一样，用户无法判断是谁在推送；虽然回应接口
本来就能作用于 Bot 消息，但需要打开表情选择器，成本高。

## What Changes

- 解析服务端 `author.bot` 与消息 `payload.webhook_name`，在作者名旁显示「BOT」徽标和
  「via Webhook 名」。
- Bot / Webhook 消息正文下方固定展示「快捷回应」👍 🎉 👀，点击即添加/取消回应，
  与现有回应计数和事件同步共用一条逻辑。
- 普通用户消息不显示徽标与快捷回应行，保持原样。

**BREAKING**：无。后端已返回 `author.bot` 与 `payload.webhook_name`，客户端只是消费。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「Bot/Webhook 消息客户端标识与快捷回应」要求。

## Impact

- **代码**：`src/net/dto.rs`、`src/data/models.rs`、`src/data/persist.rs`、`src/net/hydrate.rs`、
  `src/app.rs`、`src/ui/chat/messages.rs`、`README.md`。
- **验证**：`cargo test` 覆盖 DTO → 消息的 bot/webhook 映射；`client-e2e.sh` 不回归。
