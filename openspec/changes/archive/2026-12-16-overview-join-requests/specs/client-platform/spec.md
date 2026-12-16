# Spec Delta

## ADDED Requirements

### Requirement: 概览加入申请快捷入口

客户端 SHALL 在服务器概览展示待处理加入申请。

#### Scenario: 有待处理

- **WHEN** 当前服务器存在待处理申请
- **THEN** 显示数量、前几位申请人名称与「查看加入申请」

#### Scenario: 无待处理

- **WHEN** 当前服务器没有待处理申请
- **THEN** 显示空状态且不显示跳转按钮

#### Scenario: 跳转

- **WHEN** 点击「查看加入申请」
- **THEN** 打开服务器设置「加入申请」页

#### Scenario: 切换服务器

- **WHEN** 打开另一个服务器的设置
- **THEN** 不显示上一个服务器的申请列表
