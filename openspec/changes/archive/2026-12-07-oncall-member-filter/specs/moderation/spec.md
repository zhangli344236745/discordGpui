# Spec Delta

## ADDED Requirements

### Requirement: 值班历史按成员筛选

值班历史 SHALL 支持按成员过滤。

#### Scenario: 指定成员

- **WHEN** 请求历史并传 `user_id`
- **THEN** 只返回该成员的已结束轮班

#### Scenario: 全部成员

- **WHEN** `user_id` 为空
- **THEN** 返回所有成员的已结束轮班

#### Scenario: 未知成员

- **WHEN** `user_id` 不存在
- **THEN** 返回空数组

#### Scenario: 客户端筛选

- **WHEN** 点击成员 chip
- **THEN** 重置分页并只显示该成员历史

#### Scenario: 分页保持

- **WHEN** 在筛选状态点击「加载更多」
- **THEN** 继续使用当前成员条件
