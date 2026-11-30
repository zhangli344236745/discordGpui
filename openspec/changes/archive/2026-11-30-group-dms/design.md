# Design

## Context

1:1 私信用 `DmChannel(user_a,user_b)` 唯一对，读/写/已读都依赖该对。群组无法安全塞进同一模型，
因此新增独立表，复用 `GroupDmMessage` 与客户端消息渲染。

## Goals / Non-Goals

**Goals：** 创建群、列表/未读、文本聊天、历史分页、typing；不破坏 1:1 链路。

**Non-Goals：** 群附件/贴纸/GIF/投票、群通话、成员增删/退群、群主转让、通知推送、消息编辑/删除。

## Decisions

- **独立模型**：`group_dms` + `group_dm_members`（复合主键，含 last_read）+ `group_dm_messages`。
  `group_dm_messages.client_nonce` 全局唯一兜底幂等。
- **名称**：留空时用「其他成员名 + 的群聊」生成；总人数上限 10。
- **事件**：创建与消息通过 outbox 按成员 user scope 写入 `gateway_events` 并广播；
  typing 直接 `bus.to_user`（瞬态，不落库）。
- **客户端视图**：复用 `ViewMode::DirectMessage`，新增 `active_group: Option<String>`；
  `session_key` 为 `group:{id}`，`current_messages_*`/标题/typing 按群分支。
- **侧栏**：群组行展示名称、成员数/最近消息、未读；创建弹层复用现有好友列表。
- **已读**：打开群立即调用 read 并清零本地未读；收到新消息时若不在当前群则 +1。
- **历史**：与私信一致，`before` 游标；群组独立 `group_has_more`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 模型分裂 | 1:1 与群组各自独立，互不影响；后续可统一 |
| 群消息无附件 | 发送前提示「群组暂不支持附件」，避免静默丢失 |
| 未读不精确 | v1 仅按事件累加/清零，后续按 last_read 校准 |
| 事件顺序 | 复用 outbox 事件 id 与网关游标 |
| 群成员上限 | 服务端校验，客户端最多选 9 人 |
