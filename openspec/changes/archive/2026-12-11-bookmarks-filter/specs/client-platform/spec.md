# Spec Delta

## ADDED Requirements

### Requirement: 书签筛选

客户端 SHALL 支持按来源与保存时间筛选书签。

#### Scenario: 频道/私信

- **WHEN** 选择频道或私信
- **THEN** 只显示对应来源书签

#### Scenario: 时间

- **WHEN** 选择 7 天或 30 天
- **THEN** 只显示该时间内保存的书签

#### Scenario: 搜索叠加

- **WHEN** 同时输入搜索词
- **THEN** 在筛选结果内继续搜索

#### Scenario: 导出

- **WHEN** 应用筛选后导出
- **THEN** CSV 只包含匹配书签
