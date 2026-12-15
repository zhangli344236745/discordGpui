# Spec Delta

## ADDED Requirements

### Requirement: 模板结构预览

公开模板摘要 SHALL 返回分类与频道预览。

#### Scenario: 公开摘要

- **WHEN** 按分享码查询模板
- **THEN** 返回名称、说明、使用次数与 `preview`

#### Scenario: 预览结构

- **WHEN** `preview` 存在
- **THEN** 每项包含分类名与频道名/类型

#### Scenario: 列表接口

- **WHEN** 管理员列出模板
- **THEN** 不携带结构预览
