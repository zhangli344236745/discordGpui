# Spec Delta

## ADDED Requirements

### Requirement: 试读频道与成员预览

发现页详情 SHALL 展示服务器试读频道与成员预览。

#### Scenario: 设置试读频道

- **WHEN** 所有者选择本服文本频道
- **THEN** 详情返回该频道与最近 10 条消息

#### Scenario: 非法频道

- **WHEN** 选择非本服或非文本频道
- **THEN** 返回 400

#### Scenario: 关闭试读

- **WHEN** 所有者关闭试读频道
- **THEN** 详情不再返回频道与消息

#### Scenario: 成员预览

- **WHEN** 请求详情
- **THEN** 返回最多 8 名成员的显示名、颜色与 Bot 标记

#### Scenario: 未上架服务器

- **WHEN** 服务器未通过审核
- **THEN** 详情不可访问
