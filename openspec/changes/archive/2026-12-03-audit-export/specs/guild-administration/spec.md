# Spec Delta

## ADDED Requirements

### Requirement: 审计日志导出

审计页 SHALL 支持把当前筛选结果导出为 CSV。

#### Scenario: 导出全部

- **WHEN** 管理员点击导出且未选择类别
- **THEN** CSV 包含全部当前日志

#### Scenario: 导出筛选类别

- **WHEN** 已筛选「角色」类别后导出
- **THEN** CSV 只包含角色日志

#### Scenario: 转义

- **WHEN** 详情包含逗号、双引号或换行
- **THEN** CSV 字段正确转义且行数不变

#### Scenario: 空日志

- **WHEN** 没有可导出日志
- **THEN** 提示没有日志，不弹保存框

#### Scenario: 取消保存

- **WHEN** 用户在保存对话框取消
- **THEN** 不写文件、不提示成功
