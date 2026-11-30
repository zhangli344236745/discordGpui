# Design

## Context

频道已有 `topic/position/nsfw` 等字段，发送流程先校验权限与频道类型，再走限流与自动审核。客户端频道菜单已有操作/通知两页。

## Goals / Non-Goals

**Goals：** 服务端强制执行慢速；管理员豁免；客户端有明确反馈。

**Non-Goals：** 按角色覆盖慢速、慢速豁免角色配置、跨频道共享冷却、慢速期间排队发送。

## Decisions

- **存储**：`channels.slowmode_seconds INTEGER DEFAULT 0`，迁移 `o1e2f3a4b5c6`。
- **权限**：`ChannelPatch.slowmode_seconds` 需 `MANAGE_CHANNELS`；写入审核日志。
- **执行**：发送前查询该用户在该频道最后一条未删除消息的时间；不足窗口则 429，`retry_after` 向上取整。
- **豁免**：`MANAGE_MESSAGES` 或 `MANAGE_CHANNELS` 不检查慢速。
- **客户端**：频道键到秒数的映射来自频道树；发送后本地记录 `Instant` 冷却并按秒清理，冷却中提示剩余时间。
- **菜单**：在频道操作页追加「慢速模式」四个预设，当前值显示勾选。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| SQLite 时间无时区 | 读取后按 UTC 补齐再比较 |
| 本地冷却与服务器偏差 | 服务器仍为最终裁决；本地只做即时拦截 |
| 管理员绕过被误用 | 与 Discord 一致，依赖权限治理 |
| 菜单变高 | 仅文字/论坛频道显示，四个预设 |
