# Spec Delta

## ADDED Requirements

### Requirement: 搜索高级操作符

全文搜索 SHALL 支持频道、提及、置顶与日期操作符。

#### Scenario: 按频道过滤

- **WHEN** 查询包含 `in:#频道名`
- **THEN** 只返回名称匹配该频道的结果

#### Scenario: 按提及过滤

- **WHEN** 查询包含 `mentions:成员`
- **THEN** 只返回正文包含 `@成员` 的消息

#### Scenario: 提及当前用户

- **WHEN** 查询包含 `mentions:me`
- **THEN** 使用当前用户的用户名与显示名匹配

#### Scenario: 置顶过滤

- **WHEN** 查询包含 `pinned:true`
- **THEN** 只返回已置顶消息；`pinned:false` 反之

#### Scenario: 日期过滤

- **WHEN** 查询包含 `during:2026-12-01`
- **THEN** 只返回该 UTC 日期创建的消息

#### Scenario: 私信忽略频道

- **WHEN** 私信搜索包含 `in:`
- **THEN** 私信结果被排除

#### Scenario: 客户端离线

- **WHEN** 离线搜索包含 in/mentions/pinned
- **THEN** 本地过滤生效并更新已应用条件标签
