# Design

## Context

上一轮只在 `slash_commands` 上维护总数。要按用户/频道拆分，需要明细行；保留总数避免管理页每次
重算。

## Goals / Non-Goals

**Goals：** 看到每条命令的主要调用者与频道；内置命令同样可见。

**Non-Goals：** 完整调用日志页面、按时间范围筛选、导出 CSV、失败调用。

## Decisions

- 新表 `command_usages(id, server_id, command_id?, command_name, user_id, channel_id, created_at)`：
  - `command_name` 冗余存储，便于内置命令（无行）聚合；
  - 关键索引：`server_id`、`command_name`、`user_id`、`channel_id`，以及 `(server_id, command_name)`。
- `_record_usage` 在三个成功返回分支（help / shrug / custom）写入，并与消息/计数同一事务提交。
- 列表聚合：
  - 按 `(command_name,user_id)` 与 `(command_name,channel_id)` 分组取 `count` 和 `max(created_at)`；
  - 批量查 User / Channel 名称，避免 N+1；
  - 每组按次数、最近时间倒序取前 3。
- 总次数/最近时间优先取明细聚合；老数据没有明细时回退到 `slash_commands.use_count`。
- 客户端新增 `CommandUsageDto`，在命令行下方显示两段 10px 文本。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 明细表无限增长 | 当前按命令维度查询；后续可加保留期清理 |
| 老命令只有总数 | 回退显示总次数，明细为空 |
| 频道删除 | FK `ondelete=CASCADE`，对应明细一并清理 |
| 高并发写放大 | 每次一次 insert，事务内完成；规模可控 |
