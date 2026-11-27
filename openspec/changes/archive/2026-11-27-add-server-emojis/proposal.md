# Proposal

## Why

服务器设置里的「自定义表情」一直是客户端本地种子：可以移除/恢复，但没有上传、没有服务端存储，
消息里也无法用 `:name:` 引用真实表情。审计把这一项列为 P1 内容生态缺口。

## What Changes

- 新增 `server_emojis` 表：`server_id`、`name`、`uploader_id`、`storage_key`、`mime`、`size`，
  `(server_id, name)` 唯一。
- 新增接口：
  - `GET /servers/{id}/emojis`：成员可读，按名称排序，返回 `id/name/mime/size/url`。
  - `POST /servers/{id}/emojis`：需要 `MANAGE_SERVER`；引用已上传附件 id，复制到表情专用 key。
  - `DELETE /servers/{id}/emojis/{emoji_id}`：需要 `MANAGE_SERVER`，删除记录与文件。
- 校验：名称 `[a-z0-9_]{2,32}`、同服唯一、数量上限 `EMOJI_LIMIT=50`、单文件
  `EMOJI_MAX_BYTES=512KB`、仅 PNG/JPEG/GIF/WebP、附件必须属于调用者且已完成上传。
- 客户端：
  - 服务器设置「表情」页在线时展示真实列表、真实上传（文件选择 → 上传附件 → 登记）与删除。
  - 打开服务器时拉取表情并在后台解码为 `RenderImage` 缓存。
  - 消息正文按 `:name:` 解析，命中已缓存表情时在文本行内渲染 22px 图片；未加载或未知名称保留原文。
- 离线/演示模式保留原有本地种子与移除/恢复行为。

**BREAKING**：无。均为新增表与新增端点；`emojis` 路由不改变既有路径。

## Capabilities

### New Capabilities

- `custom-emojis`：服务器自定义表情的存储、权限、配额与消息渲染。

### Modified Capabilities

（无）

## Impact

- **后端**：`server/app/models/integration.py`、`server/app/models/__init__.py`、
  `server/app/api/v1/emojis.py`、`server/app/api/v1/__init__.py`、`server/app/config.py`、
  `server/alembic/versions/d4e5f6a7b8c9_server_emojis.py`、`server/tests/test_emojis.py`。
- **客户端**：`src/net/dto.rs`、`src/net/api.rs`、`src/app.rs`、`src/ui/chat/messages.rs`、
  `src/ui/server_settings/pages.rs`、`Cargo.toml`（`image` 非可选）。
- **文档**：`docs/functional-gaps.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`、`openspec validate --strict`。
