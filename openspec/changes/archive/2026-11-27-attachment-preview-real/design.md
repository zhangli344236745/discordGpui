# Design

## Context

`Attachment` 已有 `url` / `thumbnail_url`；预览弹层只接收附件对象，没有使用 URL。
`ensure_image` 提供按需加载与缓存，`open_external` 只允许 http(s)。

## Goals / Non-Goals

**Goals：** 图片原图预览、文件可打开、链接可复制。

**Non-Goals：** 内嵌 PDF/视频播放、下载到本地磁盘、鉴权下载代理。

## Decisions

- **原图优先**：预览弹层用 `url` 而非缩略图；缩略图只用于消息卡片。
- **按需加载**：`app.ensure_image(url, cx)` 加载原图；加载中显示提示，完成 notify 后替换。
- **打开策略**：仅 http(s) 打开；本地演示附件 URL 为空时保留复制文件名。
- **复制链接**：新增 `copy_attachment_link`，无 URL 回退文件名，避免复制空字符串。
- **关闭时机**：打开外部文件后关闭弹层，复制链接也关闭。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 大图占内存 | 预览按需加载，仅当前附件；`RenderImage` 复用缓存 |
| 本地演示附件 | 明确提示无地址，不伪造下载 |
| 外部 URL 安全 | 仅 http(s)，沿用 `open_external` |
