# Spec Delta

## ADDED Requirements

### Requirement: 语音记录排序

客户端 SHALL 允许在语音记录面板按加入时间或停留时长排序。

#### Scenario: 最新在前

- **WHEN** 用户选择「最新在前」
- **THEN** 记录按加入时间从新到旧排列

#### Scenario: 停留最长

- **WHEN** 用户选择「停留最长」
- **THEN** 记录按停留秒数从大到小排列，相同停留时长按加入时间从新到旧排列

#### Scenario: 组合与导出

- **WHEN** 与范围、频道、搜索组合后导出 CSV
- **THEN** 导出顺序与当前排序和过滤结果一致
