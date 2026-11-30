# Design

## Context

群消息与频道/1:1 的 id 空间独立；`Reaction` 表外键指向 `messages`，不能复用。
客户端工具栏与菜单目前按 `is_group` 整体隐藏，编辑/删除/回应走频道接口。

## Goals / Non-Goals

**Goals：** 群内回应、回复、编辑、删除与 1:1 对齐；事件实时同步。

**Non-Goals：** 编辑历史持久化、群主编辑他人消息、转发群消息、回应分页。

## Decisions

- **独立回应表**：`group_dm_reactions(group_message_id,user_id,emoji)`，复合主键；序列化按 viewer 标记 `me`。
- **权限**：编辑仅作者；删除作者或群主；回应需群成员。
- **事件**：更新/删除通过 outbox 按成员推送；回应走瞬态 user 事件（与频道同名）。
- **客户端路由**：在 `toggle_reaction`/`delete_message`/`commit_edit` 中按 `active_group` 选择 API。
- **UI**：工具栏保留回应/回复/更多；话题仅非群组显示；菜单隐藏话题/转发/置顶/书签/重试，
  保留编辑、复制、删除。
- **hydrate**：群消息解析 `reactions` 数组，复用频道反应结构。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 群主删他人消息无提示 | 菜单仅本人显示删除；服务端仍允许群主删除（后续可加权限提示） |
| 编辑历史缺失 | v1 只更新正文与 edited_at |
| 事件重复 | 客户端按 message id 覆盖/删除 |
| 回应幂等 | 唯一主键，重复添加忽略 |
