# Tasks

## 1. 数据

- [x] 1.1 `slash_commands` 增加 `use_count` / `last_used_at`
- [x] 1.2 Alembic 迁移（含 downgrade）

## 2. 后端

- [x] 2.1 `run_command` 累加并确保提交
- [x] 2.2 列表返回统计字段
- [x] 2.3 `test_bots.py` 断言调用统计

## 3. 客户端

- [x] 3.1 `SlashCommandDto` 增加默认字段
- [x] 3.2 命令列表显示「已调用 N 次 / 最近 HH:MM」/「内置命令」

## 4. 验证

- [x] 4.1 `pytest tests/test_bots.py` 通过
- [x] 4.2 `alembic upgrade head` 成功
- [x] 4.3 `cargo test` 通过
- [x] 4.4 `client-e2e.sh` 13 项不回归
- [x] 4.5 `openspec validate add-command-usage --strict` 通过
