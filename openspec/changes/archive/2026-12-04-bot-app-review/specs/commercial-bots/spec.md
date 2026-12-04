# Spec Delta

## ADDED Requirements

### Requirement: 应用目录上架审核

开发者 SHALL 先提交应用审核；平台管理员 MUST 审核通过后应用才进入公开目录。

#### Scenario: 送审

- **WHEN** 开发者提交名称、描述、分类合法的应用
- **THEN** 应用状态变为 `pending`，`published=false`，出现在审核队列

#### Scenario: 审核通过

- **WHEN** 平台管理员通过待审应用
- **THEN** 应用状态变为 `approved`，`published=true`，进入应用目录

#### Scenario: 审核拒绝

- **WHEN** 平台管理员拒绝且填写审核意见
- **THEN** 应用状态变为 `rejected`，开发者收到通知，可修改后重新送审

#### Scenario: 拒绝缺少意见

- **WHEN** 管理员拒绝时未填写审核意见
- **THEN** 返回 400

#### Scenario: 非管理员

- **WHEN** 普通用户访问审核队列或审核接口
- **THEN** 返回 403

#### Scenario: 兼容旧上架

- **WHEN** 开发者对应用执行 `PATCH published=true`
- **THEN** 不直接上架，而是转为送审
