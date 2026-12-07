# Spec Delta

## ADDED Requirements

### Requirement: 服务器发现页审核

服务器 SHALL 经平台管理员审核后才能出现在发现页。

#### Scenario: 提交审核

- **WHEN** 所有者简介 ≥20 字并提交
- **THEN** 状态变为 `pending`，发现页仍不展示

#### Scenario: 审核通过

- **WHEN** 平台管理员通过
- **THEN** 状态变为 `approved`，服务器出现在发现页

#### Scenario: 审核拒绝

- **WHEN** 平台管理员拒绝并填写原因
- **THEN** 状态变为 `rejected`，所有者收到通知，可修改后重提

#### Scenario: 拒绝缺少原因

- **WHEN** 拒绝时未填写意见
- **THEN** 返回 400

#### Scenario: 撤回

- **WHEN** 所有者撤回上架
- **THEN** 状态变为 `draft` 且从发现页移除

#### Scenario: 非管理员审核

- **WHEN** 非平台管理员访问审核队列或审核接口
- **THEN** 返回 403

#### Scenario: 旧公开服务器

- **WHEN** 升级前服务器已公开
- **THEN** 迁移后标记为已通过
