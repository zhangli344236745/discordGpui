# Tasks

## 1. 客户端

- [x] 1.1 `dm_has_more` 状态与 `has_more_messages` 私信分支
- [x] 1.2 `load_older_dm_messages` 分页、去重与前插
- [x] 1.3 打开私信记录服务端 `has_more`
- [x] 1.4 贴底裁剪与可恢复历史

## 2. 服务端

- [x] 2.1 私信分页测试（5 条 / limit=2）

## 3. 验证

- [x] 3.1 `pytest tests/test_dm.py`（10 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 client-e2e
- [x] 3.5 `openspec validate dm-history-pagination --strict`
