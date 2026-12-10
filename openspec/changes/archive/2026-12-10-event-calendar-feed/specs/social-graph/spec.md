# Spec Delta

## ADDED Requirements

### Requirement: 活动日历订阅

服务器 SHALL 能生成只读活动 iCal 订阅链接。

#### Scenario: 生成链接

- **WHEN** 管理员请求生成活动订阅
- **THEN** 返回一次性明文 token 对应的 `.ics` 链接

#### Scenario: 公开订阅

- **WHEN** 日历客户端请求有效订阅链接
- **THEN** 返回未来 180 天活动的 VCALENDAR

#### Scenario: 事件内容

- **WHEN** 生成 VEVENT
- **THEN** 包含标题、描述、频道地点与开始/结束时间

#### Scenario: 转义

- **WHEN** 标题或描述包含逗号、分号、反斜杠或换行
- **THEN** 按 iCal 规则转义

#### Scenario: 撤销

- **WHEN** 管理员撤销订阅
- **THEN** 旧链接返回 404

#### Scenario: 权限

- **WHEN** 非管理员请求生成或撤销
- **THEN** 返回 403
