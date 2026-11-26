# Design

## Context

服务端消息序列化已包含 `author.bot`，Webhook 投递还会把 `webhook_name` 写入 `payload`。
客户端 `AuthorDto` 之前丢掉了 `bot`，`Message` 也没有对应字段。

## Goals / Non-Goals

**Goals：** 让人一眼看出 Bot/Webhook 消息；一键回应。

**Non-Goals：** Bot 资料页、机器人管理入口改动、跨消息批量回应。

## Decisions

- `AuthorDto` 增加 `#[serde(default)] bot`；`Message` 增加 `is_bot` 与 `webhook_name`，
  持久化结构 `MessageOwned` 同步增加默认字段，旧快照仍可读取。
- 水合时 `is_bot = author.bot`，`webhook_name = payload.webhook_name`（缺失为空）。
- 作者行：`is_bot` 显示带主题色的「BOT」小胶囊；`webhook_name` 非空显示「via 名称」。
- 快捷回应只对 `is_bot` 消息出现：👍 🎉 👀；`quick_react` 新增或切换我的回应，
  与 `toggle_reaction` 共用 `flush_reaction_request` 的异步上报与失败提示。
- 回应仍走 `POST/DELETE /messages/{id}/reactions`，服务端无需改动。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 普通用户误显示 BOT | 仅使用服务端 `author.bot` 判断 |
| 旧快照缺字段 | 两个新字段都带 serde 默认值 |
| 快捷回应和已有回应重复 | 同一 emoji 走「已有则切换」分支 |
