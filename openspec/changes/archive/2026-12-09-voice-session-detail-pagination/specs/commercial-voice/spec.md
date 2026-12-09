# Spec Delta

## ADDED Requirements

### Requirement: 语音会话明细分页

管理员 SHALL 能分页查看语音会话明细。

#### Scenario: 分页

- **WHEN** 管理员请求会话明细并指定 `limit` 与 `offset`
- **THEN** 返回该页会话、总数与回显的分页参数

#### Scenario: 筛选

- **WHEN** 请求带有 `days`、`channel_id` 或 `user_id`
- **THEN** 总数与当前页只包含匹配的会话

#### Scenario: 参数边界

- **WHEN** `limit` 超出 1–50 或 `offset` 为负
- **THEN** 服务端收敛到合法范围并返回实际参数

#### Scenario: 加载更多

- **WHEN** 管理员点击「加载更多」
- **THEN** 客户端按已加载数量请求下一页并追加到列表

#### Scenario: 重置

- **WHEN** 管理员切换时间范围、筛选或服务器
- **THEN** 明细分页重置到第一页

#### Scenario: 权限

- **WHEN** 非管理员请求会话明细
- **THEN** 返回 403
