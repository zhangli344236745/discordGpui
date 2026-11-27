# Design

## Context

`POST /messages/{id}/forward` 已支持频道/私信来源与频道/私信目标，但只写 `content` 和
`payload.forward_from`。附件是独立的 `attachments` 表（`message_id` 无外键），投票是
`polls/poll_options/poll_votes` 三张表；贴纸/GIF 只在 `payload` 里，尚未后端持久化。

## Goals / Non-Goals

**Goals：** 转发后接收方能完整看到附件与投票；复制结果与原消息解耦；原消息删除/附件失效不影响转发。

**Non-Goals：** 私信附件模型、跨存储迁移、转发权限追加（沿用 `SEND_MESSAGES`）、选票迁移。

## Decisions

- **文件复制而非共享 key**：共享 key 会导致任一侧删除文件时另一侧也失效；`_copy_blob` 读取原文件、
  以 `forward/{new_id}{suffix}` 写入新 key。源文件缺失时返回 `None`，该附件跳过，不影响整体转发。
- **复制在提交前完成**：附件行与转发消息同一事务提交；复制失败只丢该附件，不产生半条消息。
  文件 IO 用 `asyncio.to_thread`，避免阻塞事件循环。
- **缩略图同步复制**：图片卡片优先用缩略图，复制后两边都可用；缩略图复制失败留空。
- **投票深拷贝**：新建 `Poll` + `PollOption`，`created_by` 记为转发者，`closed` 沿用来源状态；
  选票不复制（转发是一种新的征询，不是结果搬运）。`payload.poll_id` 指向新投票，
  `serialize` 仍按 `message_id` 查 `Poll`，所以客户端拿到的是新投票。
- **payload 附加信息**：保留 `sticker`/`gif` 原值；有附件时写 `forward_attachment_count`。
  不改 `msg_type="forward"`，客户端继续显示「转发自」。
- **DM 限制**：`dm_messages` 没有附件关系，客户端私信也不渲染附件；本轮不伪造数据，文档标注。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 大附件复制拖慢转发 | 单文件受上传上限约束；`to_thread` 不阻塞其它请求 |
| 磁盘占用翻倍 | 转发本身是独立副本，符合语义；可由清理策略回收孤儿文件 |
| 源附件文件被手工删除 | 跳过该附件，其余内容仍转发成功 |
| 投票语义误解 | 新投票零票、`created_by=转发者`，避免把原结果带走 |
| 附件行先于消息落库 | `message_id` 非外键，SQLite/Postgres 均可；同一事务保证一致性 |
