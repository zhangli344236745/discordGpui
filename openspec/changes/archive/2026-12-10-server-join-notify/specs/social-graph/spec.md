# Spec Delta

## ADDED Requirements

### Requirement: 新成员加入通知

服务器 SHALL 在开启通知时向所有者提示新成员加入。

#### Scenario: 邀请加入

- **WHEN** 成员通过邀请加入且开关开启
- **THEN** 所有者收到一条含成员名与加入来源的通知

#### Scenario: 发现页加入

- **WHEN** 成员通过发现页加入且开关开启
- **THEN** 所有者收到同类通知

#### Scenario: 关闭

- **WHEN** 所有者关闭新成员通知
- **THEN** 后续加入不再产生通知

#### Scenario: 加入者本人

- **WHEN** 所有者本人加入自己的服务器
- **THEN** 不产生通知

#### Scenario: 无频道

- **WHEN** 服务器没有任何频道
- **THEN** 跳过通知，不报错
