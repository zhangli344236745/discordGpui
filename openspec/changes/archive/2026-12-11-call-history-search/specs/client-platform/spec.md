# Spec Delta

## ADDED Requirements

### Requirement: 通话记录搜索

客户端 SHALL 支持按名称搜索通话记录。

#### Scenario: 搜索

- **WHEN** 输入好友或群组名称
- **THEN** 只显示名称包含关键词的记录

#### Scenario: 大小写

- **WHEN** 关键词大小写不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择时间范围
- **THEN** 搜索在时间结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配记录
