# Spec Delta

## ADDED Requirements

### Requirement: Webhook 最近投递预览

Webhook 列表 SHALL 返回最近一次投递消息的内容摘要，供管理页确认推送内容；摘要 MUST 去换行并限制长度。

#### Scenario: 显示最近内容

- **WHEN** Webhook 最近投递了「构建成功：main@abc」
- **THEN** 列表返回 `last_delivery_preview="构建成功：main@abc"`，管理页显示「最近：…」

#### Scenario: 长内容截断

- **WHEN** 最近消息正文超过 80 字或包含换行
- **THEN** 返回去换行后的前 80 字，界面单行省略

#### Scenario: 最新消息被删除

- **WHEN** 最近一条投递消息被删除
- **THEN** 预览退回到剩余消息中最新的一条；没有剩余时为空
