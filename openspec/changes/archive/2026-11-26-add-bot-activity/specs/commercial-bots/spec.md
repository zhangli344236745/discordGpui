# Spec Delta

## ADDED Requirements

### Requirement: Bot 最近活动

Bot 列表 SHALL 返回每个 Bot 在当前服务器内发出的消息数、最近活动时间与最近内容摘要，供管理页判断其是否在工作。

#### Scenario: 有活动

- **WHEN** Bot 已在本服务器发过 2 条消息后查看列表
- **THEN** 返回 `message_count=2`、最近时间与最近一条消息摘要

#### Scenario: 从未发言

- **WHEN** Bot 创建后未发送消息
- **THEN** `message_count=0`、时间为空，管理页显示「尚未发消息」

#### Scenario: 只统计本服务器

- **WHEN** 同一 Bot 账号也在其它服务器发言
- **THEN** 当前服务器的统计不包含其它服务器的消息

#### Scenario: 已删除消息

- **WHEN** Bot 的某条消息被删除
- **THEN** 统计数量减少，摘要回退到剩余最新一条
