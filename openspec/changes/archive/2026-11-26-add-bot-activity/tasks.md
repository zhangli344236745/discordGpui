# Tasks

## 1. 后端

- [x] 1.1 按 Bot 作者聚合服务器内消息数与最近时间
- [x] 1.2 最近内容摘要
- [x] 1.3 `test_bots.py` 断言活动字段

## 2. 客户端

- [x] 2.1 `BotDto` 增加三个默认字段
- [x] 2.2 管理页显示「已发 N 条 · 最近 HH:MM」与摘要

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-bot-activity --strict` 通过
