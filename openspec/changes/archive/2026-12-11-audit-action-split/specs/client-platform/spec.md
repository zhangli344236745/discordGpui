# Spec Delta

## ADDED Requirements

### Requirement: 审计动作拆分

客户端 SHALL 从服务端详情中拆出动作与补充内容。

#### Scenario: 有分隔符

- **WHEN** detail 为「更新了名称 / 旧 → 新」
- **THEN** action 为「更新了名称」，detail 为「旧 → 新」

#### Scenario: 无分隔符

- **WHEN** detail 只有一句
- **THEN** action 为该句，detail 为空

#### Scenario: 搜索

- **WHEN** 搜索动作关键词
- **THEN** 能匹配拆分后的 action
