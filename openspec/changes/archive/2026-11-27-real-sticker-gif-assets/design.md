# Design

## Context

贴纸/GIF 目前有三套不一致的数据：客户端 `seed_stickers` / `seed_gifs`、服务端 `system.py` 的
`GIFS`、以及消息 `payload` 里未使用的占位字段。服务端没有贴纸/GIF 消息类型，客户端点击只往本地
列表塞一条消息，在线模式下也不会同步。

## Goals / Non-Goals

**Goals：** 真实图片资产、单一目录来源、消息落库与跨端渲染、离线可回退。

**Non-Goals：** 第三方 GIF 搜索（Tenor/Giphy）、贴纸包购买/订阅、用户自制贴纸、动图体积优化、
按帧率/可见性暂停动画。

## Decisions

- **资产**：Twemoji 图形在构建脚本里放大/合成动画，产物提交仓库（约 2.5MB），服务端静态挂载
  `/catalog`。运行时不依赖外网，CC-BY 4.0 归属写在 `server/assets/catalog/README.md`。
- **目录服务**：`services/catalog.py` 是唯一清单；URL 由 `CATALOG_BASE_URL` 拼接，生产可换 CDN。
- **消息模型**：不新增表，沿用 `messages.payload`：
  - `msg_type=sticker`，`payload={"sticker": {id,name,pack,emoji,url}}`
  - `msg_type=gif`，`payload={"gif": {id,title,emoji,color,category,tags,url}}`
  这样转发（已有 payload 复制逻辑）和离线持久化都自动生效。
- **互斥校验**：`attachment_ids` / `sticker_id` / `gif_id` 最多一个，避免语义不清；贴纸/GIF 允许空正文。
- **客户端目录**：登录/首次打开服务器时 `refresh_catalog` 拉取两个接口，成功后替换种子数据；
  同时预取所有图片并解码缓存到 `emoji_images`（同一张图只解码一次）。
  `catalog_loaded` 只尝试一次，失败则保留种子，不阻塞聊天。
- **动画解码**：`decode_image_render` 识别 `GIF8` 头，用 `GifDecoder` 收集全部帧与延迟，
  统一 RGBA→BGRA 后构造多帧 `RenderImage`；静态图包装成单帧，复用同一路径。
- **发送**：点击贴纸/GIF 仍然先插入乐观消息（带 `Sending`），在线时调用 `sticker_id`/`gif_id`
  接口，响应通过 `finish_send` 替换；失败标记 `Failed` 并支持重试（重试按消息类型重发）。
- **渲染**：消息卡片优先使用缓存图片，未命中时回退 emoji 字形/色块，保证首帧与离线可用。
- **兼容**：旧本地消息没有 `id/url`，`serde(default)` + 空值判断保证反序列化与展示不炸。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 预取 44 张图占用内存 | 单图 ≤100KB、总约 2.5MB；按 URL 去重缓存 |
| 动画帧多导致 CPU | 帧数固定 12、160×160；GPUI 只在可见时绘制 |
| 目录变更导致旧消息 URL 失效 | 消息 payload 自带 URL；资产按 id 稳定命名 |
| 服务端目录不可达 | 客户端保留种子贴纸/GIF，消息发送仅本地演示 |
| 仓库含二进制资源 | 生成脚本 + 归属说明，产物约 2.5MB |
