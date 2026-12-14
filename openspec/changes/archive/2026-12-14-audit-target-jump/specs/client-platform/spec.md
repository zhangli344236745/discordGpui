# Spec Delta

## ADDED Requirements

### Requirement: 审计目标跳转

客户端 SHALL 允许从审计目标跳转到对应对象。

#### Scenario: 角色

- **WHEN** 点击角色目标「打开」
- **THEN** 打开服务器角色页并选中该角色

#### Scenario: 成员

- **WHEN** 点击成员目标「打开」
- **THEN** 打开成员页并搜索该成员

#### Scenario: 频道

- **WHEN** 点击频道目标「打开」
- **THEN** 切换到该频道

#### Scenario: 无法解析

- **WHEN** 目标找不到对应对象
- **THEN** 回退为目标筛选
