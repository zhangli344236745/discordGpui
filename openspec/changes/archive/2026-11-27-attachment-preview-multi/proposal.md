# Proposal

## Why

附件卡片此前只显示图标 + 文件名：图片附件不加载真实内容，一条消息带多个附件时也只渲染第一个。
这既不符合 `commercial-media` 的「消息展示真实文件预览」，也让多附件消息在客户端看起来像丢内容。

## What Changes

- 客户端附件模型新增 `url` / `thumbnail_url`，从后端 `attachments` 解析；兼容旧本地快照（默认空）。
- 消息新增 `attachments: Vec<Attachment>`：
  - 历史数据只有 `attachment` 时回退渲染单个；
  - 服务端返回多个附件时依次渲染全部卡片。
- 附件图片按需加载：优先缩略图，未命中时后台下载并解码，含 GIF/PNG/JPEG；
  加载中/失败保留图标占位，不阻塞消息展示。
- 通用图片缓存复用表情/贴纸的 `image_cache`，用 `image_loading` 去重避免每帧重复请求。
- `AttachmentDto` 增加 `thumbnail_url`；私信附件同样受益。

**BREAKING**：无。新增可选字段；旧快照反序列化为空 URL。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：图片附件真实预览与多附件渲染。

## Impact

- **客户端**：`src/data/models.rs`、`src/data/persist.rs`、`src/net/dto.rs`、`src/net/hydrate.rs`、
  `src/app.rs`、`src/ui/chat/messages.rs`。
- **验证**：`cargo test`、`client-e2e`；真实环境确认缩略图请求 200。
- **文档**：`docs/functional-gaps.md`。
