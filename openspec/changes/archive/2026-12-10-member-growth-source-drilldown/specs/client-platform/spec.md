# Spec Delta

## ADDED Requirements

### Requirement: 成员增长来源筛选

客户端 SHALL 支持点击来源行钻取。

#### Scenario: 点击来源

- **WHEN** 用户点击来源行
- **THEN** 应用来源筛选并重新加载统计

#### Scenario: 筛选提示

- **WHEN** 已应用来源筛选
- **THEN** 显示「筛选: 来源 ×」Chip

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 清除来源并恢复全部统计
