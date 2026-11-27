# Tasks

## 1. 模型与解析

- [x] 1.1 `Attachment` 增加 `url` / `thumbnail_url` 与 `preview_url`
- [x] 1.2 `Message.attachments` 全量列表，兼容旧 `attachment`
- [x] 1.3 持久化 Owned 类型与 `AttachmentDto` 同步
- [x] 1.4 水合时解析全部附件并回填首个附件

## 2. 渲染

- [x] 2.1 通用 `ensure_image`：后台下载、去重、解码、刷新
- [x] 2.2 图片附件卡使用缩略图，失败/加载中保留图标
- [x] 2.3 消息循环渲染全部附件

## 3. 验证与归档

- [x] 3.1 `cargo test`（78 passed）
- [x] 3.2 `client-e2e` 通过
- [x] 3.3 真实环境确认缩略图请求 200、渲染 2 张附件卡
- [x] 3.4 `openspec validate attachment-preview-multi --strict`
