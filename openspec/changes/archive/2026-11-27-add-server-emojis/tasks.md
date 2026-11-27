# Tasks

## 1. 后端模型与迁移

- [x] 1.1 `ServerEmoji` 模型与 `(server_id, name)` 唯一索引
- [x] 1.2 Alembic 迁移 `server_emojis`
- [x] 1.3 `EMOJI_MAX_BYTES` / `EMOJI_LIMIT` 配置

## 2. 后端接口

- [x] 2.1 `GET /servers/{id}/emojis`（成员可读）
- [x] 2.2 `POST /servers/{id}/emojis`（`MANAGE_SERVER`，附件复制到表情 key）
- [x] 2.3 `DELETE /servers/{id}/emojis/{emoji_id}`（`MANAGE_SERVER`，删记录与文件）
- [x] 2.4 名称/MIME/大小/数量校验与 409/413 语义
- [x] 2.5 `tests/test_emojis.py` 覆盖上传、列表、重复、删除、非法名称

## 3. 客户端

- [x] 3.1 `ServerEmojiDto` 与三个 API 请求
- [x] 3.2 `server_emoji_cache` / `emoji_images` / 后台解码缓存
- [x] 3.3 打开服务器与进入表情设置时刷新
- [x] 3.4 设置页真实列表、上传、删除与提示；离线保留演示
- [x] 3.5 消息 `:name:` 文本行内图片渲染，未知/失败保留原文
- [x] 3.6 `image` 依赖改为非可选，默认构建可解码

## 4. 验证与归档

- [x] 4.1 `pytest`（114 passed）
- [x] 4.2 `ruff` 无告警
- [x] 4.3 `cargo test`（78 passed）
- [x] 4.4 `openspec validate add-server-emojis --strict`
- [x] 4.5 更新 `docs/functional-gaps.md`
- [x] 4.6 重启后端与客户端，端到端确认表情上传与渲染
