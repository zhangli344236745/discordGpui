# Tasks

## 1. 后端

- [x] 1.1 `POST /dms/{id}/typing` 成员/屏蔽校验
- [x] 1.2 向双方广播 `TYPING_START`
- [x] 1.3 接口测试（成功、非成员 404）

## 2. 客户端

- [x] 2.1 私信输入触发 typing（3 秒节流）
- [x] 2.2 事件支持 `dm_id` 作用域
- [x] 2.3 忽略自己、名称回退
- [x] 2.4 API 封装

## 3. 验证

- [x] 3.1 `pytest tests/test_dm.py`（11 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 `client-e2e`
- [x] 3.5 `openspec validate dm-typing --strict`
