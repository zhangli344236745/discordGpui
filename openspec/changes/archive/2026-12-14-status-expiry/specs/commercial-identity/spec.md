# Spec Delta

## ADDED Requirements

### Requirement: 自定义状态过期

服务端 SHALL 支持为自定义状态设置自动清除时长。

#### Scenario: 设置时长

- **WHEN** 提交状态与非零时长
- **THEN** 保存 `expires_at = now + 时长`

#### Scenario: 永久

- **WHEN** 时长为 0
- **THEN** 不设置过期时间

#### Scenario: 超限

- **WHEN** 时长超过 10080 分钟或为负
- **THEN** 返回 422

#### Scenario: 清空状态

- **WHEN** 提交空状态
- **THEN** 同时清除过期时间

#### Scenario: 到期读取

- **WHEN** 状态已过期但尚未扫描
- **THEN** 资料/好友/成员/私信读取为空状态

#### Scenario: 扫描

- **WHEN** 扫描发现过期状态
- **THEN** 落库清除并通知本人与好友
