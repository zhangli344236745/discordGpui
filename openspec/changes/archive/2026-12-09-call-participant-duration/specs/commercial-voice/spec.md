# Spec Delta

## ADDED Requirements

### Requirement: 参与者停留时长

系统 SHALL 在通话摘要中记录并展示每位参与者的停留时长。

#### Scenario: 私信已接通

- **WHEN** 私信通话接通后结束
- **THEN** 两位参与者的时长等于通话时长

#### Scenario: 私信未接通

- **WHEN** 私信通话被拒接或响铃超时
- **THEN** 参与者时长为 0，卡片仍显示未接听/已拒绝

#### Scenario: 群组中途离开

- **WHEN** 成员提前离开群组通话
- **THEN** 其个人时长按加入至离开计算

#### Scenario: 群组结束

- **WHEN** 群组通话结束
- **THEN** 仍在场成员的时长按加入至结束计算

#### Scenario: 卡片展示

- **WHEN** 客户端渲染摘要
- **THEN** 参与者名称后显示个人时长，0 秒不显示时长

#### Scenario: 资料卡

- **WHEN** 用户点击带时长的参与者
- **THEN** 仍打开该用户资料卡
