# Spec Delta

## ADDED Requirements

### Requirement: 服务器模板

服务端 SHALL 支持把服务器分类/频道结构保存为可分享模板。

#### Scenario: 保存

- **WHEN** 有 `MANAGE_SERVER` 的成员保存模板
- **THEN** 返回唯一分享码与结构规模

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 保存或列出模板
- **THEN** 返回 403

#### Scenario: 公开摘要

- **WHEN** 按分享码查询
- **THEN** 返回名称、说明、使用次数与结构规模

#### Scenario: 使用

- **WHEN** 创建服务器时提交有效模板码
- **THEN** 按模板铺分类与频道并累加使用次数

#### Scenario: 无效码

- **WHEN** 提交不存在或已删除的模板码
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 管理员删除模板
- **THEN** 模板码立即失效
