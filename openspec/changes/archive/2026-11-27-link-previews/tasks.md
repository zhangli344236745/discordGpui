# Tasks

## 1. 后端

- [x] 1.1 `LinkPreview` 模型、迁移与配置开关
- [x] 1.2 URL 提取 / OpenGraph 解析 / 缓存
- [x] 1.3 SSRF 白名单、端口、重定向、大小与超时限制
- [x] 1.4 频道/私信提交后异步抓取并推送 MESSAGE_UPDATE
- [x] 1.5 编辑消息清除旧预览并重抓
- [x] 1.6 `EMBED_LINKS` / `ADMINISTRATOR` 权限门禁
- [x] 1.7 单元测试：提取、解析、内网拒绝、缓存

## 2. 客户端

- [x] 2.1 `LinkPreview` 模型与持久化
- [x] 2.2 频道/私信 payload.embeds 水合
- [x] 2.3 预览卡渲染与系统浏览器打开
- [x] 2.4 私信 MESSAGE_UPDATE 只合并、不增加未读
- [x] 2.5 水合单元测试

## 3. 验证

- [x] 3.1 `pytest`（含 link preview）
- [x] 3.2 `ruff`
- [x] 3.3 `cargo test`
- [x] 3.4 client-e2e
- [x] 3.5 真实链接抓取与客户端卡片截图确认
- [x] 3.6 `openspec validate link-previews --strict`
