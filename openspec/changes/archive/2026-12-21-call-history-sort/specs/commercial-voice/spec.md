# Spec Delta

## ADDED Requirements

### Requirement: 通话记录排序

客户端 SHALL 允许在通话记录面板按发起时间或通话时长排序。

#### Scenario: 最新在前

- **WHEN** 用户选择「最新在前」
- **THEN** 记录按发起时间从新到旧排列

#### Scenario: 最长通话

- **WHEN** 用户选择「最长通话」
- **THEN** 记录按通话时长秒数从大到小排列，时长相同按发起时间从新到旧排列

#### Scenario: 组合与导出

- **WHEN** 与时间范围、结果筛选、搜索组合后导出 CSV
- **THEN** 导出顺序与内容与当前过滤排序结果一致
