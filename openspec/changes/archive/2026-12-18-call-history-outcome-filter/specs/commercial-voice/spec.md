# Spec Delta

## ADDED Requirements

### Requirement: 通话记录结果筛选

客户端 SHALL 允许在通话记录面板按通话结果筛选记录，并与时间范围、搜索组合生效。

#### Scenario: 选择结果

- **WHEN** 用户点击已接通/未接来电/已拒绝/已取消筛选项
- **THEN** 列表只显示对应结果的通话记录；点击全部恢复全部结果

#### Scenario: 组合与导出

- **WHEN** 结果筛选与时间范围、搜索词同时生效后导出 CSV
- **THEN** 导出内容只包含过滤后的记录；无匹配时按空列表处理

#### Scenario: 英文标签

- **WHEN** 英文界面查看结果筛选项
- **THEN** 显示 All / Connected / Missed / Declined / Cancelled
