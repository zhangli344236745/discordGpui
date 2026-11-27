# Tasks

## 1. 后端

- [x] 1.1 `DmMessageCreate` 增加 `sticker_id` / `gif_id`
- [x] 1.2 目录校验与 payload 写入，未知 id 404
- [x] 1.3 附件/贴纸/GIF 互斥 400
- [x] 1.4 `tests/test_dm.py` 覆盖贴纸、GIF、非法与互斥

## 2. 客户端

- [x] 2.1 私信贴纸/GIF 请求构造函数
- [x] 2.2 私信视图在线发送走接口并替换乐观消息
- [x] 2.3 离线保持本地演示

## 3. 验证与归档

- [x] 3.1 `pytest`（118 passed）
- [x] 3.2 `ruff` 无告警
- [x] 3.3 `cargo test`（78 passed）
- [x] 3.4 `client-e2e` 通过
- [x] 3.5 `openspec validate dm-sticker-gif --strict`
