# Tasks

## 1. 资源与脚本

- [x] 1.1 `scripts/build-catalog-assets.py` 生成 24 张贴纸、20 个动画 GIF
- [x] 1.2 Twemoji CC-BY 归属说明
- [x] 1.3 `/catalog` 静态挂载与 `CATALOG_BASE_URL`

## 2. 后端目录与消息

- [x] 2.1 `services/catalog.py` 统一清单与 URL
- [x] 2.2 `GET /stickers`、`GET /gifs/search` 返回真实资源
- [x] 2.3 `sticker_id`/`gif_id` 消息落库与 payload
- [x] 2.4 未知 id 404、附件/贴纸/GIF 互斥 400
- [x] 2.5 测试覆盖目录、静态资源、消息类型

## 3. 客户端

- [x] 3.1 Sticker/Gif 增加 id/url，持久化兼容旧数据
- [x] 3.2 登录后拉取目录并预解码（含 GIF 多帧）
- [x] 3.3 弹层展示真实图片，在线发送走接口与重试
- [x] 3.4 消息卡片/贴纸卡/GIF 卡使用真实图片，缺失回退

## 4. 验证与归档

- [x] 4.1 `pytest`（116 passed）
- [x] 4.2 `ruff` 无告警
- [x] 4.3 `cargo test`（78 passed）
- [x] 4.4 `client-e2e` 13 项通过
- [x] 4.5 `openspec validate real-sticker-gif-assets --strict`
- [x] 4.6 重启后端与 4 个客户端，日志确认目录与资源拉取
