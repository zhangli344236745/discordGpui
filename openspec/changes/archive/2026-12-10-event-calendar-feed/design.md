# Design

## 令牌

- 明文 token 只在生成时返回一次，服务端仅存 SHA-256。
- 每个服务器一个活动订阅 token，重新生成会替换旧链接。
- 撤销后旧链接立即 404。

## Feed

- 路径：`GET /api/v1/event-feeds/{token}.ics`，无需登录。
- 范围：开始时间在过去 1 天到未来 180 天。
- 每个 VEVENT：
  - UID、DTSTAMP、DTSTART、DTEND；
  - SUMMARY=标题；
  - DESCRIPTION=描述或分类；
  - LOCATION=频道名。
- 文本转义反斜杠、分号、逗号与换行。
- 返回 `text/calendar; charset=utf-8` 且不缓存。

## 客户端

- 活动面板「订阅日历」调用生成接口，复制 URL 并显示提示。
- 离线模式提示无法生成。
