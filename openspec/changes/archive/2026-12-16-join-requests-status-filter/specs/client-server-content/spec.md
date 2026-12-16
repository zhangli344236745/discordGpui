# Spec Delta

## ADDED Requirements

### Requirement: 加入申请状态筛选

客户端 SHALL 支持按状态查看加入申请。

#### Scenario: 切换状态

- **WHEN** 点击待处理/已通过/已拒绝
- **THEN** 重新拉取对应状态的第一页并清空旧列表

#### Scenario: 历史展示

- **WHEN** 查看已通过或已拒绝
- **THEN** 显示状态文字，已拒绝记录显示拒绝理由

#### Scenario: 角标

- **WHEN** 查看非待处理状态
- **THEN** 待处理角标数量保持不变

#### Scenario: 全部通过

- **WHEN** 处于已通过/已拒绝或仍有未加载页
- **THEN** 不显示「全部通过」
