# Spec Delta

## ADDED Requirements

### Requirement: 审计日志搜索

客户端 SHALL 支持按关键词搜索审计日志。

#### Scenario: 匹配字段

- **WHEN** 输入关键词
- **THEN** 操作者、动作或详情包含关键词的日志被保留

#### Scenario: 大小写

- **WHEN** 关键词大小写与日志不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择类别
- **THEN** 搜索在类别结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配日志
