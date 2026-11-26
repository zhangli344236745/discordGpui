# Proposal

## Why

斜杠命令管理页只能看到名称、类型与响应，管理员无法知道哪些命令真的被用过；也无法判断
某个自定义命令是否已经废弃。

## What Changes

- `slash_commands` 增加 `use_count`、`last_used_at`，每次成功执行自定义/内置行命令时累加。
- `GET /servers/{id}/commands` 返回这两个字段；纯内置 `help`/`shrug` 仍显示为 0。
- 管理页每条命令显示「已调用 N 次 / 最近 HH:MM」，内置命令显示「内置命令」。
- 新增 Alembic 迁移为已有数据库补列（默认 0 / NULL）。

**BREAKING**：无。响应新增字段；迁移可回滚。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：补充「斜杠命令调用统计」要求。

## Impact

- **后端**：`server/app/models/integration.py`、`server/app/api/v1/bots.py`、
  `server/alembic/versions/b2c3d4e5f6a7_slash_command_usage.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`alembic upgrade head`、`cargo test`、`client-e2e.sh`。
