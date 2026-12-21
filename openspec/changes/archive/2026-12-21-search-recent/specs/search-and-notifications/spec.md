# Spec Delta

## ADDED Requirements

### Requirement: 搜索中心最近搜索

客户端 SHALL 持久化最近搜索词并在搜索中心空查询时提供快捷复用。

#### Scenario: 记录最近搜索

- **WHEN** 用户在搜索框按回车，或点击某条搜索结果
- **THEN** 当前搜索词被记录到最近搜索首位，大小写不敏感去重且最多保留 8 条，并持久化

#### Scenario: 快捷复用

- **WHEN** 搜索框为空且存在最近搜索记录
- **THEN** 搜索中心显示「最近搜索」与 chips；点击 chip 写入搜索框并立即执行搜索

#### Scenario: 清空记录

- **WHEN** 用户点击「清空」或恢复默认设置/重置演示数据
- **THEN** 最近搜索列表清空，后续不再显示快捷 chips
