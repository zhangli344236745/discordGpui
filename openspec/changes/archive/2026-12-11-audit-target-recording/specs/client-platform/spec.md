# Spec Delta

## ADDED Requirements

### Requirement: 审计目标搜索

客户端 SHALL 保存审计目标并支持搜索。

#### Scenario: 保存

- **WHEN** 接收审计条目
- **THEN** 保存 target 字段

#### Scenario: 搜索

- **WHEN** 搜索目标 ID
- **THEN** 匹配 target
