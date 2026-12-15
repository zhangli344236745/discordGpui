# Spec Delta

## ADDED Requirements

### Requirement: 设置页英文覆盖

客户端 SHALL 为设置页静态小标题、标签、说明与空状态提供英文文案。

#### Scenario: 小标题

- **WHEN** English 界面打开设置页
- **THEN** 分组与字段标签显示英文

#### Scenario: 说明

- **WHEN** 显示规则/权限/邀请/通知说明
- **THEN** 显示英文说明且保留占位符

#### Scenario: 空状态

- **WHEN** 列表为空
- **THEN** 空状态文案显示英文

#### Scenario: 用户内容

- **WHEN** 列表项是角色名、频道名等用户内容
- **THEN** 原样显示
