# Tasks

## 1. 后端

- [x] 1.1 `GET /dms/{id}/read-states`
- [x] 1.2 返回名字/颜色/最后已读/时间
- [x] 1.3 `test_dm.py` 覆盖已读回执

## 2. 客户端

- [x] 2.1 `api::dm_read_states`
- [x] 2.2 打开/加载私信时刷新
- [x] 2.3 复用读者填充与已读/已送达状态

## 3. 验证

- [x] 3.1 `pytest tests/test_dm.py` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-dm-read-receipts --strict` 通过
