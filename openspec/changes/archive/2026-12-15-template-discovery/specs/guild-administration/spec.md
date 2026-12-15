# Spec Delta

## ADDED Requirements

### Requirement: 模板公开目录

服务端 SHALL 提供公开模板目录。

#### Scenario: 默认排序

- **WHEN** 请求模板目录
- **THEN** 按使用次数降序返回

#### Scenario: 搜索

- **WHEN** 提供 `q`
- **THEN** 只返回名称或说明匹配的模板

#### Scenario: 数量

- **WHEN** 提供 `limit`
- **THEN** 返回不超过该数量的模板

#### Scenario: 非法数量

- **WHEN** `limit` 小于 1 或大于 50
- **THEN** 返回 422
