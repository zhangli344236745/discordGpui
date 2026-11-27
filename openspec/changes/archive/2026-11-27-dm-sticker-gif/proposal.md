# Proposal

## Why

贴纸/GIF 在频道内已经落库并跨端同步，但私信里点击贴纸/GIF 仍只生成本地演示消息，
重启或换端就消失，与频道行为不一致。

## What Changes

- `POST /dms/{dm_id}/messages` 接受 `sticker_id` / `gif_id`：
  - 校验目录并写入 `payload.sticker` / `payload.gif`，`type` 为 `sticker` / `gif`；
  - 与附件互斥；未知 id 返回 404；空内容但带贴纸/GIF 合法。
- 客户端私信视图的贴纸/GIF 点击改为在线走接口，复用乐观消息与 `finish_dm_send`；
  离线或演示数据仍保持本地消息。
- 由于 `dm_message_from` 已解析 payload，贴纸/GIF 在私信消息列表中直接渲染。

**BREAKING**：无。新增可选请求字段。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：私信贴纸与 GIF 消息。

## Impact

- **后端**：`schemas/dm.py`、`api/v1/dms.py`、`tests/test_dm.py`。
- **客户端**：`src/net/api.rs`、`src/app.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e`、`openspec validate --strict`。
