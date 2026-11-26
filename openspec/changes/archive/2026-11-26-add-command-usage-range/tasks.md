# Tasks

## 1. 后端

- [x] 1.1 `range_days` 查询参数与时间过滤
- [x] 1.2 范围模式使用明细聚合，不回退历史总数
- [x] 1.3 `test_bots.py` 断言范围查询

## 2. 客户端

- [x] 2.1 `CommandUsageRange` 与 `days()`
- [x] 2.2 `server_commands` 携带 `range_days`
- [x] 2.3 切换范围清缓存并重新拉取
- [x] 2.4 管理页「统计范围」筛选

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-command-usage-range --strict` 通过
