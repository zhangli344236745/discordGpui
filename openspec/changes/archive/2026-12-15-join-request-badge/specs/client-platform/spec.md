# Spec Delta

## ADDED Requirements

### Requirement: 加入申请角标

客户端 SHALL 在服务器设置侧栏展示待处理加入申请数量。

#### Scenario: 打开设置

- **WHEN** 打开服务器设置
- **THEN** 拉取当前服务器待处理数量并显示角标

#### Scenario: 无申请

- **WHEN** 待处理数量为 0
- **THEN** 不显示角标

#### Scenario: 实时通知

- **WHEN** 收到当前服务器的新加入申请通知
- **THEN** 更新角标；若正在加入申请页则刷新列表

#### Scenario: 处理申请

- **WHEN** 通过或拒绝申请
- **THEN** 列表与角标数量同步更新

#### Scenario: 无权限

- **WHEN** 非管理员打开设置
- **THEN** 静默忽略 403，不影响其它设置页
