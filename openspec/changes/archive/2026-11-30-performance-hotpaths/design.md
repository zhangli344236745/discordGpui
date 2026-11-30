# Design

## Context

`_message_out` 对每条消息执行作者查询、附件查询、回应查询；历史接口循环调用。图片通过 `ensure_image` 异步加载后写入 `emoji_images`，此前是普通 `HashMap`，没有容量限制。

## Goals / Non-Goals

**Goals：** 消除群消息历史 N+1；图片内存有明确上限；行为与响应字段保持兼容。

**Non-Goals：** 频道/私信序列化重构、图片磁盘缓存、LRU 热度排序、压缩解码优化。

## Decisions

- **批量查询**：一次取用户、一次取附件、一次取回应；用 `message_id` 分组后在内存拼装。
- **兼容**：保留 `_message_out` 单条封装委托批量函数，写路径无需改动。
- **查询回归**：测试在发完 20 条消息后监听 `before_cursor_execute`，断言 SELECT ≤ 12。
- **图片缓存**：引入泛型 `BoundedCache<V>`，FIFO 顺序队列 + HashMap；容量 256。
- **纯函数式测试**：用 `BoundedCache<i32>` 验证淘汰与覆盖，不依赖图片解码。

## Risks / Trade-offs

| 风险 | 应对 |
| --- | --- |
| IN 查询参数过多 | 历史接口单页 ≤100，SQLite 参数上限内 |
| FIFO 淘汰热点图片 | 256 项足够常用表情；后续可换 LRU |
| 查询断言脆弱 | 阈值 12 远高于实际 4~6，仍能捕获 N+1 |
| 并发加载重复 | 既有 `image_loading` 去重保持不变 |
