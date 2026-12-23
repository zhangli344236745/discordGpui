# Spec Delta

## ADDED Requirements

### Requirement: 事件订阅搜索

客户端 SHALL 在服务器事件订阅列表提供关键词搜索。

#### Scenario: 过滤事件订阅

- **WHEN** 管理员在事件订阅搜索框输入关键字
- **THEN** 只显示 URL 或订阅事件名包含该关键字（不区分大小写、忽略首尾空白）的订阅，删除仍作用于对应订阅

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配的事件订阅
- **THEN** 显示「没有匹配的事件订阅。」；清空关键字后恢复显示全部事件订阅
