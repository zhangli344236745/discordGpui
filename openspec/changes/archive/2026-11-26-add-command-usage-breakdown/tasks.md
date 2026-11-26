# Tasks

## 1. 数据

- [x] 1.1 `CommandUsage` 模型与 `command_usages` 表
- [x] 1.2 Alembic 迁移（含 downgrade）

## 2. 后端

- [x] 2.1 `_record_usage`：help / shrug / custom 成功时写入
- [x] 2.2 列表返回 `usage_users` / `usage_channels`（前 3）
- [x] 2.3 内置命令也按 command_name 聚合
- [x] 2.4 `test_bots.py` 断言用户/频道明细

## 3. 客户端

- [x] 3.1 `CommandUsageDto` 与两个数组字段
- [x] 3.2 管理页显示「用户：…」「频道：…」

## 4. 验证

- [x] 4.1 `pytest tests/test_bots.py` 通过
- [x] 4.2 `alembic upgrade head` 成功
- [x] 4.3 `cargo test` 通过
- [x] 4.4 `client-e2e.sh` 13 项不回归
- [x] 4.5 `openspec validate add-command-usage-breakdown --strict` 通过
