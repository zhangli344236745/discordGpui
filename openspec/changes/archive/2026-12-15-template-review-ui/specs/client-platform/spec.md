# Spec Delta

## ADDED Requirements

### Requirement: 模板审核页

客户端 SHALL 为平台管理员提供模板举报处理页。

#### Scenario: 可见性

- **WHEN** 当前用户是平台管理员
- **THEN** 设置侧栏出现「模板审核」

#### Scenario: 非管理员

- **WHEN** 当前用户不是平台管理员
- **THEN** 侧栏不显示该分类；接口 403 时给出提示

#### Scenario: 列表

- **WHEN** 进入模板审核
- **THEN** 展示待处理举报的模板、举报人、时间、原因与说明

#### Scenario: 下架

- **WHEN** 点击「下架模板」
- **THEN** 调用 takedown 并刷新列表

#### Scenario: 驳回

- **WHEN** 点击「驳回」
- **THEN** 调用 reject 并刷新列表
