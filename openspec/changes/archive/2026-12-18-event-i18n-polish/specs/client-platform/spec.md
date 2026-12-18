# Spec Delta

## ADDED Requirements

### Requirement: 日程面板英文动态文案

客户端英文界面下日程面板 SHALL 完整显示英文静态与动态文案。

#### Scenario: 表单与按钮

- **WHEN** 英文界面打开活动创建/编辑表单与活动卡片
- **THEN** 开始时间/持续时间标签与报名/取消报名按钮显示英文

#### Scenario: 报名摘要

- **WHEN** 英文界面渲染已报名且本人发起的活动卡片
- **THEN** 报名摘要显示 `N attending · You're going · Hosted by you`；中文界面保持「N 人报名 · 你已报名 · 你发起」
