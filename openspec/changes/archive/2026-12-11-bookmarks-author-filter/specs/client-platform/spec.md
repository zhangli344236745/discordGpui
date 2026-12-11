# Spec Delta

## ADDED Requirements

### Requirement: 书签按作者筛选

客户端 SHALL 支持按作者筛选书签。

#### Scenario: 点击作者

- **WHEN** 点击书签作者
- **THEN** 只显示该作者的书签

#### Scenario: 清除

- **WHEN** 点击筛选 Chip
- **THEN** 恢复全部作者

#### Scenario: 组合筛选

- **WHEN** 同时使用搜索、来源或时间
- **THEN** 所有条件叠加
