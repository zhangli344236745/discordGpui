# Design

## 数据

`automod_rules` 新增：

- `trigger`：`keyword` / `link` / `mention_spam`，默认 `keyword`。
- `config` JSON：
  - `allow_domains`：允许的域名列表，子域名自动放行。
  - `max_links`：单条消息链接数上限，0 = 不限制。
  - `mention_limit`：单条消息提及人数阈值，默认 5。

关键词仍存 `automod_keywords` 表。

## 判定

- 关键词：正文包含任一关键词，大小写不敏感。
- 链接：提取 `http(s)://` URL；数量超过 `max_links` 或域名不在白名单时命中。
  - 白名单为空表示不按域名限制。
  - 子域名匹配：`a.example.com` 命中 `example.com`。
- 提及：正则统计 `@name`（含 `@everyone` / `@here`），达到阈值命中。
- 规则按服务器启用顺序执行；命中 `block` 即拒绝，`warn` 收集警告。

## 接口

- 创建/更新规则接受 `trigger`、`allow_domains`、`max_links`、`mention_limit`。
- 规则输出带同样字段，旧客户端忽略未知字段。
- 试跑接口复用同一扫描逻辑。

## 取舍

- v1 按单条消息判定，不做跨消息时间窗口速率限制；避免额外状态与后台任务。
- 不内置公共域名信誉库；允许域名由管理员维护。
