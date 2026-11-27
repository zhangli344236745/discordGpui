# Design

## Context

频道消息通过 `sticker_id` / `gif_id` 在服务端校验目录并写 payload；私信已有 `type` 与 `payload`
字段，但发送接口没有贴纸/GIF 入口，客户端也只在频道视图调用接口。

## Goals / Non-Goals

**Goals：** 私信贴纸/GIF 可落库、跨端渲染、与频道一致；失败有错误反馈。

**Non-Goals：** 私信贴纸包浏览改造、GIF 搜索 API 变更、私信消息重试入口（与现状一致）。

## Decisions

- **接口复用**：`DmMessageCreate` 增加两个可选字段，服务端用 `catalog.sticker_out/gif_out` 生成
  payload；不新开路径，客户端只需两个新的请求构造函数。
- **互斥**：`attachment_ids` / `sticker_id` / `gif_id` 最多一个，语义与频道发送一致。
- **客户端**：`send_sticker` / `send_gif` 增加私信分支：
  - 先插入乐观消息（带 `Sending`），在线时调用 `send_dm_sticker_message` / `send_dm_gif_message`；
  - 成功后 `finish_dm_send` 按 nonce 替换为服务端消息；
  - 失败标记 `Failed`，与普通私信消息一致。
- **渲染**：`dm_message_from` 已复用 `apply_payload_media`，无需新增渲染逻辑。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| nonce 冲突 | 时间戳 + 会话消息数，沿用现有规则 |
| 私信重复发送 | 服务端 `client_nonce` 幂等，重复请求返回已有消息 |
| 客户端与频道分支不同步 | 两个发送函数结构对称，便于后续统一 |
