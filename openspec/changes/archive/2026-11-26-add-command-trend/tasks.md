# Tasks

## 1. 后端

- [x] 1.1 按天分组统计命令调用
- [x] 1.2 返回 `usage_trend` / `trend_days`（零填充）
- [x] 1.3 `test_bots.py` 断言 14/7 点与总和

## 2. 客户端

- [x] 2.1 `CommandTrendPoint` DTO
- [x] 2.2 管理页迷你柱状图与峰值/暂无提示

## 3. 验证

- [x] 3.1 `pytest tests/test_bots.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-command-trend --strict` 通过
