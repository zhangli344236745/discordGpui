# Tasks

## 1. 后端

- [x] 1.1 `DmMessageCreate` 接受 `attachment_ids`
- [x] 1.2 发送私信时绑定附件并设置 `type=attachment`
- [x] 1.3 `dm_service` 单条/列表返回 `attachments`
- [x] 1.4 转发到私信复制附件与 sticker/gif payload
- [x] 1.5 私信来源转发同样复制附件
- [x] 1.6 `tests/test_dm.py` 覆盖发送、列表与转发

## 2. 客户端

- [x] 2.1 `DmMessageDto` 解析附件
- [x] 2.2 私信消息复用附件卡片与 payload 贴纸/GIF
- [x] 2.3 私信发送带附件时上传后发送，支持失败重试

## 3. 验证与归档

- [x] 3.1 `pytest`（117 passed）
- [x] 3.2 `ruff` 无告警
- [x] 3.3 `cargo test`（78 passed）
- [x] 3.4 `client-e2e` 通过
- [x] 3.5 `openspec validate dm-attachments --strict`
