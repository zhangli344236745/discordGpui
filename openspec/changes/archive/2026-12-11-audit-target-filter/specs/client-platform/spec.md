# Spec Delta

## ADDED Requirements

### Requirement: 审计目标展示与筛选

客户端 SHALL 展示审计目标并支持钻取。

#### Scenario: 角色目标

- **WHEN** 审计目标为角色 ID
- **THEN** 显示角色名

#### Scenario: 成员/频道目标

- **WHEN** 目标可解析
- **THEN** 显示成员名或频道名

#### Scenario: 未知目标

- **WHEN** 无法解析
- **THEN** 显示原始 ID

#### Scenario: 筛选

- **WHEN** 点击目标或目标 Chip
- **THEN** 应用/清除目标筛选

#### Scenario: 组合

- **WHEN** 同时使用类别、成员、时间或搜索
- **THEN** 所有条件叠加
