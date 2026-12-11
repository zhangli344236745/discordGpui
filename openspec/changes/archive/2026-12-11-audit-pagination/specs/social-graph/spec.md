# Spec Delta

## ADDED Requirements

### Requirement: 审计分页游标

审计接口 SHALL 支持按 `before` 游标加载更早日志。

#### Scenario: 游标

- **WHEN** 请求带最旧条目 ID
- **THEN** 返回该条之前的日志

#### Scenario: 末页

- **WHEN** 没有更早日志
- **THEN** `items` 为空且 `has_more=false`

#### Scenario: 越界

- **WHEN** 游标不存在
- **THEN** 返回空列表，不报错
