# Spec Delta

## ADDED Requirements

### Requirement: 加入审批

服务端 SHALL 支持服务器开启发现页加入审批。

#### Scenario: 开启

- **WHEN** 管理员设置 `join_approval=true`
- **THEN** 后续发现页加入返回 `pending` 而不直接成为成员

#### Scenario: 重复申请

- **WHEN** 同一用户重复申请
- **THEN** 返回同一条待处理申请

#### Scenario: 通过

- **WHEN** 管理员通过申请
- **THEN** 用户成为成员并收到通知，触发成员加入流程

#### Scenario: 拒绝与重新申请

- **WHEN** 管理员拒绝后用户再次申请
- **THEN** 原记录重置为 pending

#### Scenario: 权限

- **WHEN** 普通成员列出或处理申请
- **THEN** 返回 403

#### Scenario: 关闭

- **WHEN** `join_approval=false`
- **THEN** 发现页加入立即成为成员
