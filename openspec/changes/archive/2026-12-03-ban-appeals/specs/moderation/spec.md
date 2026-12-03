# Spec Delta

## ADDED Requirements

### Requirement: 封禁申诉

被封禁用户 SHALL 能提交申诉；管理员 MUST 能通过或拒绝，通过后解除封禁。

#### Scenario: 提交申诉

- **WHEN** 被封禁用户从发现页加入失败并提交不少于 10 字的申诉
- **THEN** 创建 pending 申诉

#### Scenario: 重复提交

- **WHEN** 同一用户已有 pending 申诉再次提交
- **THEN** 返回已有申诉，不创建重复记录

#### Scenario: 未封禁用户

- **WHEN** 未封禁用户提交申诉
- **THEN** 返回 400

#### Scenario: 管理员通过

- **WHEN** 管理员通过申诉
- **THEN** 删除封禁记录，用户可重新加入，并收到通知

#### Scenario: 管理员拒绝

- **WHEN** 管理员拒绝申诉
- **THEN** 封禁保持，用户收到通知

#### Scenario: 越权处理

- **WHEN** 无 `MANAGE_SERVER` 用户查看或处理申诉
- **THEN** 返回 403

#### Scenario: 客户端入口

- **WHEN** 加入失败提示封禁
- **THEN** 自动打开申诉弹窗
