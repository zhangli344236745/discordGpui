# Spec Delta

## ADDED Requirements

### Requirement: Webhook 投递统计

服务器 Webhook 列表 SHALL 返回每个 Webhook 的累计投递数与最近投递时间，供管理页判断其是否正常工作；已删除的消息 MUST NOT 计入。

#### Scenario: 有投递记录

- **WHEN** Webhook 已成功投递 2 条消息后查看列表
- **THEN** 该 Webhook 返回 `delivery_count=2` 与最近一条消息的 `last_delivery_at`

#### Scenario: 从未投递

- **WHEN** Webhook 创建后还没有投递
- **THEN** `delivery_count=0`、`last_delivery_at=null`，客户端显示「尚未投递」

#### Scenario: 已删除消息

- **WHEN** 投递出的消息被删除
- **THEN** 统计数量相应减少，最近时间取剩余消息中最新的
