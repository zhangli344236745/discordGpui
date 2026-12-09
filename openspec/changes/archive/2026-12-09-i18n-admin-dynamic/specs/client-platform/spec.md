# Spec Delta

## ADDED Requirements

### Requirement: 管理页动态统计英文化

客户端 SHALL 在 English 下翻译设置页与服务器设置页的动态统计文案。

#### Scenario: 应用审核

- **WHEN** 显示权限数、评分、安装数或审核意见
- **THEN** 使用英文模板，数字与评分不变

#### Scenario: 数据与免打扰

- **WHEN** 显示消息/频道数、快照条目、免打扰时段或周几
- **THEN** 使用英文

#### Scenario: 值班与覆盖率

- **WHEN** 显示值班窗口、班次或覆盖率
- **THEN** 使用英文

#### Scenario: Bot/Webhook

- **WHEN** 显示 Bot 消息数、最近活动、Webhook 投递与最近状态
- **THEN** 使用英文

#### Scenario: 权限与成员

- **WHEN** 显示权限、频道、等级、邀请、成员总数或举报原因
- **THEN** 使用英文标签

#### Scenario: 趋势

- **WHEN** 显示近 7/30/N 天趋势
- **THEN** 使用英文时间范围

#### Scenario: 未覆盖文案

- **WHEN** 动态字符串尚未分支
- **THEN** 回退中文，不影响功能
