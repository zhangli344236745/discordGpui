# Design

## 数据来源

- 安装：`bot_tokens` 按 `server_id` 去重，取最早 `created_at` 作为安装时间；`revoked=false` 视为活跃。
- 消息：`messages` 关联 `channels`，限定应用 Bot 用户、安装服务器、未删除、时间窗内。
- 每日序列：Python 聚合 UTC 日期，避免 SQLite/Postgres 日期函数差异。

## 输出

```json
{
  "days": 7,
  "total_installations": 2,
  "active_installations": 2,
  "new_installations": 2,
  "total_messages": 12,
  "active_servers": 2,
  "daily": [{"date": "2026-12-04", "messages": 5, "installations": 1}],
  "servers": [{"server_id": "...", "server_name": "...", "messages": 8, "active": true}]
}
```

## 范围

- `days` 1–90，默认 7。
- 服务器排行最多 10 条。
- 只统计安装服务器内 Bot 用户发出的消息。

## 取舍

- 不统计应用安装前的消息；
- 不做留存/日活用户指标，避免引入额外事件表；
- 轮换令牌不计为新安装。
