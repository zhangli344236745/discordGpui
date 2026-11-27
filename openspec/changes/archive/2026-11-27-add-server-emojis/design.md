# Design

## Context

附件上传已有两段式流程：`POST /uploads` 登记大小/MIME，`PUT upload_url` 落盘，`Attachment.uploaded`
标记完成，文件通过 `LocalStorage`/`S3Storage` 的 `url_for` 暴露。表情是图片，复用这条链路可以避免
重复实现大小、MIME 嗅探与配额逻辑。

## Goals / Non-Goals

**Goals：** 管理员上传/删除服务器表情；成员可读；消息 `:name:` 渲染真实图片；失败不影响消息与其它表情。

**Non-Goals：** 表情包/分类、跨服共享、审核队列、动图帧率控制、表情搜索、从消息一键添加表情。

## Decisions

- **数据模型**：`ServerEmoji` 独立表而不是复用 `Attachment`。表情生命周期与消息附件独立，
  附件删除不应让历史消息里的表情失效。创建时把附件内容复制到
  `server/{server_id}/emojis/{emoji_id}{suffix}`，之后可安全删除原附件。
- **两段式登记**：`POST /servers/{id}/emojis` 接收 `attachment_id`，校验归属、`uploaded`、
  MIME 白名单、`EMOJI_MAX_BYTES`，再复制文件。这样客户端只保留一套上传实现。
- **权限**：读取不限（服务器成员上下文即可），写入要求 `MANAGE_SERVER`；与服务器设置其它写操作一致。
- **配额**：`EMOJI_LIMIT` 按服务器计数，达到上限返回 400；单文件上限返回 413。
- **错误语义**：同名 409；非法名称 422（Pydantic pattern）；附件缺失/非本人 404；非图片 400。
- **客户端加载**：打开服务器或进入设置「表情」页时拉取列表；对每个 URL 用 `ureq` 在后台线程取字节，
  用 `image` 解码为 RGBA→BGRA，构造 `RenderImage` 存入 `emoji_images`。列表先渲染占位，
  图片就绪后 `cx.notify()` 刷新。
- **消息渲染**：`render_text` 本来就按片段拼 `h_flex`（提及 pill 已用此机制）。在 `:` 分支尝试匹配
  `[a-z0-9_]{2,32}` 且两侧闭合的名称，命中缓存则 flush 文本并插入 22px `img`，否则按普通字符处理。
  因此表情天然与文本同行、可换行，不需要单独的图片行。
- **离线回退**：`server_emoji_cache` 为空或未登录时，设置页走原有本地种子 UI。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| 表情图片一次性全量下载 | 单文件 ≤512KB、单服 ≤50，且仅当前服务器；失败静默保留 `:name:` |
| `RenderImage` 常驻内存 | 按 URL 去重缓存，切换服务器不清理但数量有上限 |
| 复制附件导致磁盘翻倍 | 创建后可删除原附件；表情文件独立于消息生命周期 |
| 名称大小写歧义 | 仅允许小写字母/数字/下划线，避免跨端不匹配 |
| GPUI 文本行内基线对齐 | 图片固定 22px、与 14.5px 文本同高行，`items_center` 对齐 |
