# Spec Delta

## ADDED Requirements

### Requirement: 成员加入时长筛选

客户端 SHALL 支持按加入时长筛选成员。

#### Scenario: 新成员

- **WHEN** 选择「新成员（7 天）」
- **THEN** 只显示近 7 天加入的成员

#### Scenario: 老成员

- **WHEN** 选择「老成员（30 天）」
- **THEN** 只显示加入超过 30 天的成员

#### Scenario: 计数

- **WHEN** 显示筛选
- **THEN** 每个筛选显示实时人数

#### Scenario: 导出

- **WHEN** 应用加入时长筛选
- **THEN** CSV 只导出匹配成员

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 筛选标签显示英文
