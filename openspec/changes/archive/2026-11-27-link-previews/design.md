# Design

## Context

消息发送必须快，抓取外部页面不能阻塞响应；同时服务端不能被用作内网探测代理。客户端已有通用
图片缓存 `ensure_image`，可直接加载 og:image。

## Goals / Non-Goals

**Goals：** 链接可预览、失败无感、外部抓取安全可控、编辑后预览更新。

**Non-Goals：** oEmbed/YouTube 专用解析、多链接卡片、图片代理与转码、JS 渲染页面。

## Decisions

- **异步后置**：消息提交并广播后 `asyncio.create_task` 抓取，成功发 `MESSAGE_UPDATE`；
  失败静默（INFO 日志）。抓取任务不持久化，重启丢失的预览在下次编辑/重发时补齐。
- **缓存表**：`link_previews.url` 唯一；成功 7 天、失败 1 小时；命中缓存直接返回。
- **SSRF 防护**：
  - scheme 仅 http/https，端口仅 80/443；
  - `socket.getaddrinfo` 解析所有地址，任一为私有/回环/链路本地/保留/组播/未指定即拒绝；
  - 重定向手动跟随（≤3），每一跳重新校验；拒绝 `localhost` / `.local`；
  - 流式读取，超过 512KB 截断；非 `text/html` 直接放弃。
- **解析**：`html.parser` 提取 og:* / twitter:* / description / title；相对图片用最终 URL 解析。
- **权限**：频道需 `EMBED_LINKS` 或 `ADMINISTRATOR`（管理员不展开全部权限位）；私信不校验。
- **客户端**：`payload.embeds` 持久化到 `link_preview`；卡片复用 `ensure_image`；
  打开链接仅允许 http(s) 交给 `open`/`xdg-open`。
- **私信更新**：`MESSAGE_UPDATE` 若带 `dm_id` 走 `update_dm_message`，只合并已有项，不增加未读。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| SSRF / 内网探测 | 地址校验 + 端口限制 + 手动重定向 + 大小/超时限制 |
| DNS 重绑定 | 解析与连接之间仍有窗口；生产可改为固定 IP 连接 + Host 头 |
| 外部站点慢 | 3 秒超时、异步执行，不阻塞发送 |
| 抓取流量 | 缓存 + 512KB 上限 + 仅 text/html |
| 隐私 | 关闭开关即完全不抓取；客户端仅加载用户可见消息的预览图 |
