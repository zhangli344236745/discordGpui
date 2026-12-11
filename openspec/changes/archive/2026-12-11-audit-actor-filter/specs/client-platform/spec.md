# Spec Delta

## ADDED Requirements

### Requirement: 审计按成员筛选

客户端 SHALL 支持按操作者筛选审计日志。

#### Scenario: 点击成员

- **WHEN** 点击日志中的操作者
- **THEN** 只显示该操作者的审计记录

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 恢复全部操作者

#### Scenario: 组合筛选

- **WHEN** 同时使用类别、时间或关键词
- **THEN** 所有条件叠加生效

#### Scenario: 切换服务器

- **WHEN** 切换服务器
- **THEN** 清空操作者筛选与关键词
