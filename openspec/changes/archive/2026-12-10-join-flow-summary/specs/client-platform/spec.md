# Spec Delta

## ADDED Requirements

### Requirement: 入群设置预览

客户端 SHALL 在服务器概览展示入群流程摘要。

#### Scenario: 自动角色

- **WHEN** 已配置入群角色
- **THEN** 摘要显示角色名称列表

#### Scenario: 欢迎频道

- **WHEN** 已配置欢迎频道
- **THEN** 摘要显示频道名

#### Scenario: 未配置

- **WHEN** 角色或频道未配置
- **THEN** 显示「未配置」

#### Scenario: 通知开关

- **WHEN** 新成员通知开启或关闭
- **THEN** 摘要显示对应状态

#### Scenario: 英文

- **WHEN** 语言为英文
- **THEN** 摘要使用英文
