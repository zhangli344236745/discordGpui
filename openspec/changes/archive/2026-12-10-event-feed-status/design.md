# Design

## 数据

- `servers.event_feed_created_at`：最近一次生成订阅的时间。
- 撤销时同时清空 token 哈希与时间。

## 接口

- `GET /servers/{id}/events/feed-token`：
  - 权限 `MANAGE_SERVER`；
  - 返回 `{enabled, created_at}`。
- 状态为派生值：token 哈希非空即开启。

## 客户端

- 打开活动面板时拉取状态，失败保持未开启。
- 已开启时在筛选行显示日期 Chip，点击可刷新。
- 生成成功后刷新状态；撤销后立即清空。
- 切换服务器清空状态。
