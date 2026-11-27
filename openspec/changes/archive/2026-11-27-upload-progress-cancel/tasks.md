# Tasks

## 1. 后端

- [x] 1.1 `received_bytes` 列与迁移
- [x] 1.2 PATCH 分片、complete、DELETE 取消
- [x] 1.3 offset 校验与 offset=0 重置
- [x] 1.4 分片 API 测试（完整、偏移错误、取消）

## 2. 客户端

- [x] 2.1 网络线程按 256KB 分片并写 `AtomicU64`
- [x] 2.2 取消标记检查与 DELETE 清理
- [x] 2.3 上传任务状态与 200ms ticker
- [x] 2.4 输入区进度条、百分比与取消按钮
- [x] 2.5 worker 测试：进度值、取消清理

## 3. 验证

- [x] 3.1 `pytest`（media 7 passed）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`（85 passed）
- [x] 3.4 client-e2e
- [x] 3.5 分片 API 实测
- [x] 3.6 `openspec validate upload-progress-cancel --strict`
