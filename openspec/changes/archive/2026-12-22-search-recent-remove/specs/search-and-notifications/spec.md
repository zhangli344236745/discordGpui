# Spec Delta

## ADDED Requirements

### Requirement: 最近搜索单条移除

客户端 SHALL 允许在搜索中心逐条移除最近搜索记录。

#### Scenario: 移除单条

- **WHEN** 用户点击某条最近搜索右侧的 ×
- **THEN** 只移除该条记录并持久化，不触发搜索，其余最近搜索保持不变
