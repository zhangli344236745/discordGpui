# Spec Delta

## ADDED Requirements

### Requirement: 批量处理加入申请

服务端 SHALL 支持一次处理多条加入申请。

#### Scenario: 批量通过

- **WHEN** 管理员提交 approve 与多个 pending ID
- **THEN** 这些申请通过并入群，返回 approved 数量

#### Scenario: 批量拒绝

- **WHEN** 管理员提交 reject 与理由
- **THEN** pending 申请拒绝并通知申请人，返回 rejected 数量

#### Scenario: 跳过

- **WHEN** 列表含非 pending 或不存在的 ID
- **THEN** 计入 skipped 不报错

#### Scenario: 数量限制

- **WHEN** `request_ids` 为空或超过 50
- **THEN** 返回 422

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 调用
- **THEN** 返回 403
