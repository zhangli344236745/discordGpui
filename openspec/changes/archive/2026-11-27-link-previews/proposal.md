# Proposal

## Why

`EMBED_LINKS` 权限一直存在，但服务端和客户端都没有链接预览：消息里的 URL 只是纯文本。
这是聊天体验里最容易被感知的内容缺口之一。

## What Changes

- 服务端新增链接预览服务：
  - 从消息正文提取第一个 http(s) URL；
  - 抓取页面 OpenGraph / title / description / og:image，生成
    `{url,title,description,image,site_name,color}`；
  - 结果写入 `link_previews` 缓存表（成功 7 天、失败 1 小时），避免重复抓取；
  - 安全：仅 http/https + 80/443、拒绝私有/回环/链路本地/保留地址、最多 3 次重定向、
    3 秒超时、最多 512KB、仅 text/html；
  - 消息提交后异步抓取，成功通过 `MESSAGE_UPDATE` 推送；编辑正文会清除旧预览并重新抓取。
- 频道消息需要 `EMBED_LINKS` 或 `ADMINISTRATOR`；私信不需要权限。
- 客户端：
  - `Message.link_preview` 从 `payload.embeds[0]` 解析并持久化；
  - 消息下方渲染预览卡（站点名/标题/摘要/域名 + 可选图片），点击用系统浏览器打开；
  - 支持私信 `MESSAGE_UPDATE`（编辑、预览补全），只替换已有消息、不增加未读。

**BREAKING**：无。新增表、可选字段与配置；关闭 `LINK_PREVIEW_ENABLED` 即完全停用抓取。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `content-tools`：链接预览卡片与抓取。

## Impact

- **后端**：`services/link_preview.py`、`models/misc.py`、`models/__init__.py`、
  `api/v1/{messages,dms}.py`、`config.py`、迁移 `e5f6a7b8c9d0`、`tests/test_link_preview.py`。
- **客户端**：`data/{models,persist}.rs`、`net/hydrate.rs`、`app.rs`、`ui/chat/messages.rs`。
- **文档**：`docs/operations.md`、`docs/functional-gaps.md`。
