# Spec Delta

## ADDED Requirements

### Requirement: 已读回执读者搜索

客户端 SHALL 在已读回执详情浮层提供按读者名称搜索的过滤入口。

#### Scenario: 过滤读者

- **WHEN** 用户在已读回执搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的读者，头部仍显示读者总数

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的读者
- **THEN** 显示「没有匹配的读者。」；清空关键字后恢复显示全部读者
