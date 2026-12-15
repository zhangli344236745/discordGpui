# Spec Delta

## ADDED Requirements

### Requirement: 模板举报与下架

服务端 SHALL 支持举报并下架公开模板。

#### Scenario: 举报

- **WHEN** 登录用户举报存在模板
- **THEN** 创建待处理举报并通知平台管理员

#### Scenario: 去重

- **WHEN** 同一用户再次举报同一模板
- **THEN** 更新原举报并返回 merged

#### Scenario: 下架

- **WHEN** 管理员选择 takedown
- **THEN** 模板从公开目录/摘要/按码创建中消失

#### Scenario: 恢复

- **WHEN** 管理员恢复模板
- **THEN** 模板重新公开

#### Scenario: 权限

- **WHEN** 非平台管理员访问审核接口
- **THEN** 返回 403

#### Scenario: 驳回

- **WHEN** 管理员选择 reject
- **THEN** 举报标记 rejected，模板保持公开
