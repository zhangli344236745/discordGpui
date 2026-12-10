# Spec Delta

## ADDED Requirements

### Requirement: 活动搜索

客户端 SHALL 支持按关键词搜索活动。

#### Scenario: 匹配字段

- **WHEN** 用户输入关键词
- **THEN** 标题、描述、频道或发起人包含关键词的活动被保留

#### Scenario: 大小写

- **WHEN** 关键词大小写与活动内容不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择状态或个人筛选
- **THEN** 搜索在筛选结果内继续过滤

#### Scenario: 无结果

- **WHEN** 没有活动匹配关键词
- **THEN** 显示「没有匹配的活动」

#### Scenario: 英文界面

- **WHEN** 语言为英文
- **THEN** 搜索占位与空状态为英文
