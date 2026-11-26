# Tasks

## 1. 数据映射

- [x] 1.1 `AuthorDto.bot` 与 `Message.is_bot/webhook_name`（含持久化兼容）
- [x] 1.2 水合频道消息与私信消息的 bot / webhook 字段
- [x] 1.3 单测覆盖 bot 与普通消息映射

## 2. UI 与交互

- [x] 2.1 作者行「BOT」徽标与「via Webhook 名」
- [x] 2.2 Bot 消息「快捷回应」👍 🎉 👀
- [x] 2.3 `quick_react` 与现有回应共用上报/失败提示

## 3. 验证

- [x] 3.1 `cargo test` 通过
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate add-bot-message-badge --strict` 通过
