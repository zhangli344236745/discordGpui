# Design

## Context

斜杠命令分为自定义命令（`slash_commands` 行）与纯内置 `help`/`shrug`（无行）。执行入口在
`run_command`，自定义响应是 ephemeral，不会落消息表。

## Goals / Non-Goals

**Goals：** 记录自定义命令的调用次数与最近时间；管理页可见；旧库可迁移。

**Non-Goals：** 每次调用的明细日志、按用户统计、内置命令统计、调用失败统计。

## Decisions

- 在 `slash_commands` 上直接加 `use_count`（Integer, default 0）与 `last_used_at`（DateTime）。
  比单独 usage 表简单，管理页一次查询即可。
- `run_command` 在找到 `command` 行后立即累加并写时间：
  - `help` 分支在返回前 `commit`；
  - `shrug` 分支复用已有消息提交；
  - 自定义分支返回前 `commit`。
- 纯内置命令没有行，保持 0；客户端对 `kind=builtin` 显示「内置命令」。
- Alembic 迁移 `b2c3d4e5f6a7`：`server_default="0"` 保证旧行非空，可 `downgrade`。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 忘记提交导致统计丢失 | 三个返回分支都确保 commit |
| 旧数据库缺列 | 提供 Alembic 迁移并在部署说明中执行 |
| 高并发计数竞争 | 当前单库行更新；后续可改原子 `UPDATE ... use_count = use_count + 1` |
