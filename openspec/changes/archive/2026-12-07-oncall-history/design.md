# Design

## 接口

`GET /servers/{id}/oncall/history?limit=20&offset=0`

- 只返回 `ends_at <= now` 的轮班；
- 按结束时间倒序；
- 多取一条判断 `has_more`；
- 返回 `next_offset`。

## 客户端

- 视图新增 `history`；
- 首次进入重置并加载 20 条；
- 「加载更多」按 offset 追加；
- 与未来列表、周/月日历互斥显示。

## 取舍

- 不做归档压缩或删除策略；
- 不提供按成员筛选；
- v1 使用 offset 分页，数据量可控。
