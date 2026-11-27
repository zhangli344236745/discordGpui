# Design

## Context

后端附件序列化已返回 `url` 与 `thumbnail_url`，但客户端 `Attachment` 只有文件名/大小/类型，
附件卡片用图标占位；消息模型只有 `attachment: Option<Attachment>`，多附件被截断。

## Goals / Non-Goals

**Goals：** 图片附件显示真实缩略图；多附件全部可见；失败/离线有占位。

**Non-Goals：** 图片查看器缩放/下载另存、视频附件内联播放、附件上传多选（发送仍为单个）。

## Decisions

- **模型兼容**：保留 `attachment` 作为「首个附件」的兼容字段，新增 `attachments` 全量列表；
  渲染优先用 `attachments`，为空时回退 `attachment`。旧快照/本地草稿不需要迁移。
- **按需加载**：附件 URL 随消息到达，渲染时调用 `ensure_image(url, cx)`：
  - 命中 `image_cache` 直接返回；
  - 未命中则用 `image_loading`（`RefCell<HashSet<String>>`）标记在途，后台线程 `ureq` 下载，
    `decode_image_render` 解码（GIF 多帧），完成后写缓存并 `cx.notify()`。
  - 同一 URL 每帧只发起一次请求；加载失败仅保留占位，不重试刷屏。
- **渲染**：图片卡 300×150 `ObjectFit::Cover`，点击仍打开现有预览浮层；文件卡不变。
- **缩略图优先**：`preview_url()` 先取 `thumbnail_url`，再退回原图，减少流量与解码成本。
- **缓存复用**：与自定义表情、贴纸/GIF 共用 `emoji_images`（内部即通用图片缓存），按 URL 去重。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 渲染期间发请求导致卡顿 | 请求在后台执行器，UI 只插入一次任务 |
| 失败重试风暴 | `image_loading` 只在成功/失败后移除；同一帧不重复 |
| 缓存无限增长 | 仅缓存已展示的附件；后续可加 LRU |
| 旧快照字段缺失 | `serde(default)` + 空 URL 判断 |
