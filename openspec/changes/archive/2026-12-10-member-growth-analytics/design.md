# Design

## 数据

- `member_events`：服务器、用户、`join|leave`、来源、时间。
- 来源：`create`、`invite`、`discover`、`leave`。
- 索引 `(server_id, created_at)` 支持按窗口查询。

## 接口

- `MANAGE_SERVER` 权限，`days` 限制 1–90，默认 30。
- 汇总 joins/leaves/net，daily 按日期，sources 只统计加入来源。
- 返回按来源数量降序，数量相同按来源名排序。

## 客户端

- 「增长」页进入时拉取；7/30/90 天切换重新请求。
- 卡片展示加入/离开/净增、每日柱状与来源 Top 5。
- 无数据时显示空状态；失败静默保留旧数据。
