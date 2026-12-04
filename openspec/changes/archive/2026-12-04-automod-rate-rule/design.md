# Design

## 判定

- `rate_limit`：窗口内允许的消息条数，1–100。
- `rate_window_seconds`：时间窗秒数，1–3600。
- 查询 `messages` 关联 `channels`，条件：
  - 同一 `server_id`
  - 同一 `author_id`
  - `deleted_at IS NULL`
  - `created_at > now - window`
- 已存在条数 `>= limit` 时命中，返回 `"N 条 / Ns（上限 M）"` 作为匹配详情。

## 为什么不用内存计数

- DB 计数天然支持多实例、重启与跨频道；
- 无需后台清理任务；
- 与消息落库同源，避免广播丢失导致误判。

## 行为

- 消息创建：触发 block 则 422，不落库；warn 则落库并返回 warnings。
- 消息编辑：`apply_rate=False`，避免编辑历史消息被频率规则误伤。
- 试跑：无作者上下文，跳过 rate 规则。

## 取舍

- v1 按服务器统计所有频道，不区分频道与角色豁免；
- 依赖 `messages(created_at)` 查询，数据量大时可后续加组合索引。
