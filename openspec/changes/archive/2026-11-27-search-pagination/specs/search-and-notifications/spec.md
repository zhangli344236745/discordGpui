# Spec Delta

## ADDED Requirements

### Requirement: 搜索结果分页

客户端 SHALL 支持加载更多搜索结果；服务端 MUST 正确返回 `has_more`，单来源与多来源一致。
分页 MUST 不重复、不遗漏。

#### Scenario: 超过一页

- **WHEN** 关键词命中 5 条而 limit=2
- **THEN** 首屏返回 2 条且 `has_more=true`

#### Scenario: 继续加载

- **WHEN** 用户点击「加载更多」
- **THEN** 以最后一条命中 id 为 `before` 拉取下一页并追加，结果按 id 去重

#### Scenario: 取完

- **WHEN** 已返回全部命中
- **THEN** `has_more=false`，界面不再显示加载按钮

#### Scenario: 单来源

- **WHEN** 范围仅当前服务器
- **THEN** `has_more` 仍按实际命中数判断，不因只查频道而恒为 false
