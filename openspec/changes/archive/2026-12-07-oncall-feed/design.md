# Design

## 导出

`GET /servers/{id}/oncall/export?days=30` 返回版本、服务器与轮班数组。

## 订阅

- `POST /servers/{id}/oncall/feed-token` 生成随机令牌，只返回一次 URL；
- 服务端只存 SHA-256 哈希；
- `GET /oncall/{token}.ics` 无需登录，按哈希查找服务器；
- 返回未来 60 天、未结束的轮班；
- 每次生成新令牌会使旧链接失效；
- `DELETE` 撤销当前令牌。

## iCal

标准 VCALENDAR/VEVENT：

- UID 使用轮班 id；
- DTSTART/DTEND 为 UTC；
- SUMMARY「值班：成员名」；
- DESCRIPTION 使用轮班备注。

## 客户端

值班卡片新增三个操作：导出 JSON 到剪贴板、生成订阅链接并复制、撤销订阅。

## 取舍

- 订阅链接是 bearer 凭据，不提供只读权限细分；
- 不做 WebCal 自动发现；
- 不导出历史轮班。
