# Design

## Context

`Invite.uses` 只做原子自增，`accept_invite` 在成员已存在时不会增加。设置页只有邀请列表与创建表单。

## Goals / Non-Goals

**Goals：** 记录真实加入事件；提供服务器级与邀请码级增长；权限与现有设置页一致。

**Non-Goals：** 邀请点击/预览统计、按渠道归因、图表渲染、导出 CSV。

## Decisions

- **模型**：`invite_uses(invite_code, server_id, user_id, created_at)`；邀请删除级联删除记录。
- **写入**：仅在 `accept_invite` 真正新增 `ServerMember` 时插入一条；重复接受不写入。
- **接口**：`GET /servers/{id}/invite-analytics` 要求 `MANAGE_SERVER`；一次查询 uses 与 invites，内存聚合。
- **返回**：`total_joins`、`unique_users`、`last_7_days`、`invites[]`，按加入数降序。
- **客户端**：进入邀请设置页拉取，展示汇总卡与最多 6 条邀请码表现。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 历史 uses 无明细 | 回溯从新表开始，旧 uses 仍显示在列表 |
| 时区 | created_at 统一按 UTC 补齐后比较 |
| 大批量记录 | 单服务器查询；后续可分页/聚合表 |
| 权限 | 与邀请列表一致，要求 MANAGE_SERVER |
