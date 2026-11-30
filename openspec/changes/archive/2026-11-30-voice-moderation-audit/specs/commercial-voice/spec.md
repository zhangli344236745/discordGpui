# Spec Delta

## ADDED Requirements

### Requirement: 语音治理审计

语音频道治理操作成功后 MUST 写入服务器审核日志，记录操作者、目标与动作，并可通过 `kind=voice` 查询。

#### Scenario: 静音记录

- **WHEN** 管理员静音某参与者
- **THEN** 审核日志新增 `voice` 条目，detail 包含「静音」与目标显示名

#### Scenario: 关闭摄像头记录

- **WHEN** 管理员关闭某参与者摄像头
- **THEN** 审核日志记录「关闭摄像头」、操作者与目标 user_id

#### Scenario: 移出记录

- **WHEN** 管理员移出参与者
- **THEN** 审核日志记录「移出」及目标

#### Scenario: 无权限

- **WHEN** 非管理员尝试治理
- **THEN** 返回 403 且不写入审核日志
