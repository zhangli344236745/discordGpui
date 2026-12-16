# Spec Delta

## ADDED Requirements

### Requirement: 模板目录排序

服务端 SHALL 支持公开模板目录按热门或最新排序。

#### Scenario: 热门

- **WHEN** `sort=popular` 或省略
- **THEN** 按使用次数降序、创建时间倒序

#### Scenario: 最新

- **WHEN** `sort=recent`
- **THEN** 按创建时间倒序

#### Scenario: 非法排序

- **WHEN** `sort` 不在允许值内
- **THEN** 返回 422
