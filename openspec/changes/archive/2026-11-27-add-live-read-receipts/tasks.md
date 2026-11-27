# Tasks

## 1. 后端

- [x] 1.1 `READ_RECEIPT` / `DM_READ_RECEIPT` 事件
- [x] 1.2 频道手动/自动已读时广播
- [x] 1.3 私信发送/标记已读时给双方广播
- [x] 1.4 pytest 断言事件载荷

## 2. 客户端

- [x] 2.1 处理 channel 回执事件并刷新
- [x] 2.2 处理 DM 回执事件并刷新

## 3. 验证

- [x] 3.1 `pytest` 通过
- [x] 3.2 `cargo test` 通过
- [x] 3.3 `client-e2e.sh` 13 项不回归
- [x] 3.4 `openspec validate add-live-read-receipts --strict` 通过
