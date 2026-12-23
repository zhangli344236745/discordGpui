# Spec Delta

## ADDED Requirements

### Requirement: 我的工单搜索

客户端 SHALL 在支持与状态页的「我的工单」列表提供关键词搜索。

#### Scenario: 过滤工单

- **WHEN** 用户在搜索框输入关键字
- **THEN** 只显示主题或正文包含该关键字（不区分大小写、忽略首尾空白）的工单

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的工单
- **THEN** 显示「没有匹配的工单。」；清空关键字后恢复显示全部工单
