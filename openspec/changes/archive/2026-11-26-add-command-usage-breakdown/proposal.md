# Proposal

## Why

命令调用统计只有总次数与最近时间，管理员仍不知道「是谁在用」「在哪个频道用」；无法判断某个
命令是否只被单个用户或单个频道使用。

## What Changes

- 新增 `command_usages` 明细表：每次成功执行记录服务器、命令（自定义行 id + 名称）、用户、频道、
  时间；纯内置 help/shrug 也记录，command_id 为空。
- `GET /servers/{id}/commands` 为每条命令返回：
  - `usage_users`：调用最多的前 3 个用户（名称 + 次数 + 最近时间）
  - `usage_channels`：调用最多的前 3 个频道（名称 + 次数 + 最近时间）
- 管理页在统计行下方显示「用户：阿岚 3 · 小明 1」「频道：#一般 4 · #dev 1」。
- 内置命令也显示真实归属，不再只是 0 次。

**BREAKING**：无。新增表与响应字段；迁移可回滚。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：扩展斜杠命令统计为按用户/频道细分。

## Impact

- **后端**：`server/app/models/integration.py`、`server/app/api/v1/bots.py`、
  `server/alembic/versions/c3d4e5f6a7b8_command_usage_details.py`、`server/tests/test_bots.py`。
- **客户端**：`src/net/dto.rs`、`src/ui/server_settings/pages.rs`、`README.md`。
- **验证**：`pytest tests/test_bots.py`、`alembic upgrade head`、`cargo test`、`client-e2e.sh`。
