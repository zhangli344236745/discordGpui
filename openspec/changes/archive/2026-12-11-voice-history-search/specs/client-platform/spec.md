# Spec Delta

## ADDED Requirements

### Requirement: 语音记录搜索

客户端 SHALL 支持按服务器或频道搜索语音记录。

#### Scenario: 搜索

- **WHEN** 输入服务器或频道名称
- **THEN** 只显示匹配记录

#### Scenario: 大小写

- **WHEN** 关键词大小写不同
- **THEN** 仍能匹配

#### Scenario: 组合筛选

- **WHEN** 已选择范围与时间
- **THEN** 搜索在结果内继续过滤

#### Scenario: 导出

- **WHEN** 应用搜索后导出
- **THEN** CSV 只包含匹配记录
