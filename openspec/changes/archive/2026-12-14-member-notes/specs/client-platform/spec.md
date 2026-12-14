# Spec Delta

## ADDED Requirements

### Requirement: 审核备注浮层

客户端 SHALL 在成员菜单提供审核备注入口。

#### Scenario: 打开

- **WHEN** 在服务器成员菜单点击「审核备注」
- **THEN** 拉取并展示该成员备注列表

#### Scenario: 添加

- **WHEN** 输入正文并点击添加或按 Enter
- **THEN** 提交并刷新列表

#### Scenario: 删除

- **WHEN** 备注允许删除且点击删除
- **THEN** 删除并刷新

#### Scenario: 失败

- **WHEN** 拉取或提交失败
- **THEN** 浮层内显示错误

#### Scenario: 离线

- **WHEN** 离线
- **THEN** 本地追加/删除备注用于演示
