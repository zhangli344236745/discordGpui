# Spec Delta

## ADDED Requirements

### Requirement: 机器人 / Webhook 列表搜索

客户端 SHALL 在服务器机器人 / Webhook 设置页为机器人与 Webhook 列表提供名称搜索。

#### Scenario: 搜索机器人

- **WHEN** 管理员在机器人搜索框输入关键字
- **THEN** 只显示名称包含该关键字（不区分大小写、忽略首尾空白）的机器人，撤销仍作用于对应机器人

#### Scenario: 搜索 Webhook

- **WHEN** 管理员在 Webhook 搜索框输入关键字
- **THEN** 只显示名称包含该关键字的 Webhook，撤销仍作用于对应 Webhook

#### Scenario: 无匹配

- **WHEN** 关键字没有匹配项
- **THEN** 机器人列表显示「没有匹配的机器人。」，Webhook 列表显示「没有匹配的 Webhook。」
