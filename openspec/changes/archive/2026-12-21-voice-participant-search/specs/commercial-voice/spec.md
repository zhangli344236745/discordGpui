# Spec Delta

## ADDED Requirements

### Requirement: 语音房间参与者搜索

客户端 SHALL 在语音房间面板提供按名称搜索参与者的过滤入口。

#### Scenario: 过滤参与者

- **WHEN** 用户输入关键字
- **THEN** 只显示名称包含关键字（不区分大小写）的参与者，包含本人的匹配规则同样生效

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配任何参与者
- **THEN** 面板显示「没有匹配的参与者」

#### Scenario: 清空搜索

- **WHEN** 搜索框清空
- **THEN** 恢复显示本人与全部参与者
