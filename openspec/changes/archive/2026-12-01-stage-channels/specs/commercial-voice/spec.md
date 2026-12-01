# Spec Delta

## ADDED Requirements

### Requirement: Stage 频道

服务器 SHALL 支持 Stage 频道：主持人开始活动、成员加入听众或申请发言、主持人允许发言、发起人/管理员结束；听众 MUST 默认闭麦。

#### Scenario: 创建 Stage

- **WHEN** 管理员创建频道并选择 Stage
- **THEN** 频道类型为 stage，可加入语音房间

#### Scenario: 开始活动

- **WHEN** 管理员填写主题开始 Stage
- **THEN** 创建进行中实例，发起人成为发言者，广播 STAGE_UPDATE

#### Scenario: 加入听众

- **WHEN** 成员加入 Stage
- **THEN** 成为听众并自动闭麦

#### Scenario: 申请发言

- **WHEN** 听众申请发言
- **THEN** 进入上麦申请列表，等待主持人

#### Scenario: 允许发言

- **WHEN** 主持人允许某申请者发言
- **THEN** 该成员成为发言者并自动开麦

#### Scenario: 结束

- **WHEN** 发起人或管理员结束 Stage
- **THEN** 状态变为 ended，客户端关闭 Stage 页面状态

#### Scenario: 权限

- **WHEN** 普通成员尝试开始、允许发言或结束
- **THEN** 返回 403

#### Scenario: 状态校准

- **WHEN** 客户端打开 Stage 频道
- **THEN** 拉取当前活动与成员角色

#### Scenario: 广播

- **WHEN** Stage 成员或状态变化
- **THEN** 服务器广播 STAGE_UPDATE，客户端同步发言者与听众
