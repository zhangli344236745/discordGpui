# Spec Delta

## ADDED Requirements

### Requirement: 收件箱提醒筛选

客户端收件箱 SHALL 提供「提醒」来源筛选，仅显示 `kind=reminder` 的提醒通知。

#### Scenario: 筛选提醒通知

- **WHEN** 用户在收件箱点击「提醒」筛选
- **THEN** 列表只显示提醒类型通知并展示对应数量；其他来源通知隐藏

#### Scenario: 与未读筛选组合

- **WHEN** 收件箱处于未读筛选且存在未读提醒通知
- **THEN** 未读列表包含该提醒通知，且「提醒」筛选计数反映未读结果
