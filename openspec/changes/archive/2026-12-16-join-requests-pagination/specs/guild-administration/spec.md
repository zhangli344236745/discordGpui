# Spec Delta

## ADDED Requirements

### Requirement: 加入申请分页

服务端 SHALL 分页返回加入申请。

#### Scenario: 首页

- **WHEN** 请求分页且数量超过 limit
- **THEN** 返回前 limit 条、`has_more=true` 与 `total`

#### Scenario: 下一页

- **WHEN** 提供上一页末尾 ID 作为 `before`
- **THEN** 返回更早的记录

#### Scenario: 末页

- **WHEN** 剩余不足一页
- **THEN** `has_more=false`

#### Scenario: 状态过滤

- **WHEN** 指定 `status`
- **THEN** 只返回该状态记录，total 也按状态统计

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER`
- **THEN** 返回 403/404
