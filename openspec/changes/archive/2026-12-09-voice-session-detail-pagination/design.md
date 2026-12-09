# Design

## 接口

- 路径：`GET /servers/{server_id}/voice/analytics/sessions`
- 参数：
  - `days`：1–90，默认 7；
  - `channel_id`、`user_id`：可选；
  - `limit`：1–50，默认 20；
  - `offset`：>= 0，默认 0。
- 返回：
  - `total`：筛选后的会话总数；
  - `limit`、`offset`：实际使用的分页参数；
  - `items`：按 `left_at` 倒序的当前页。
- 权限：`MANAGE_SERVER`。

## 实现

- 抽出 `_voice_rows` 复用会话查询与筛选。
- 抽出 `_session_item` 复用字段序列化与名称回退。
- 90 天窗口内先在内存过滤，再切片分页；数据规模可控。
- 用户/频道名批量查询仅针对当前页 ID。

## 客户端

- 统计刷新成功后，用 `recent_sessions` 初始化明细分页（首屏 20 条）。
- `voice_sessions_total` 取 `totals.sessions`。
- 点击「加载更多」按当前已加载数量作为 `offset` 请求下一页并追加。
- 加载中禁重复点击；失败显示提示，保留已加载内容。
- 时间范围、筛选、服务器变化时重置列表与分页状态。

## 取舍

- 不一次性返回全部会话，避免大响应与长列表卡顿。
- 本轮不做明细 CSV；后续可在分页接口上追加导出。
