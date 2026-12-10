# Spec Delta

## ADDED Requirements

### Requirement: 服务器管理页长尾国际化

客户端 SHALL 在英文界面下把服务器管理页的条件文案与动态计数显示为英文。

#### Scenario: 成员与审核

- **WHEN** 英文界面查看成员筛选、封禁、值班或审核提示
- **THEN** 计数、当前标记与提示为英文

#### Scenario: 加成

- **WHEN** 英文界面查看加成等级与进度
- **THEN** 次数、剩余次数与已解锁状态为英文

#### Scenario: 机器人与 Webhook

- **WHEN** 英文界面查看机器人、Webhook 或命令统计
- **THEN** 空状态、投递状态与调用次数为英文

#### Scenario: 权限与法务

- **WHEN** 英文界面查看权限范围、未知频道或法务持有备注
- **THEN** 使用英文文案

#### Scenario: 中文界面

- **WHEN** 语言为简体中文
- **THEN** 保持原有中文文案
