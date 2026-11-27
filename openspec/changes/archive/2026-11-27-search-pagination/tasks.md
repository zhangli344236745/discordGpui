# Tasks

## 1. 服务端

- [x] 1.1 各来源按 `limit + 1` 取数
- [x] 1.2 `has_more` 按实际总数判断
- [x] 1.3 5 条命中 / limit=2 的分页测试

## 2. 客户端

- [x] 2.1 `search_has_more` / `search_loading_more`
- [x] 2.2 `before` 游标与追加去重
- [x] 2.3 结果底部「加载更多」按钮

## 3. 验证

- [x] 3.1 `pytest tests/test_search.py`
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate search-pagination --strict`
