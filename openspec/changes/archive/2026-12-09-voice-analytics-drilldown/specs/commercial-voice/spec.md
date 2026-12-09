# Spec Delta

## ADDED Requirements

### Requirement: 语音统计钻取

管理员 SHALL 能按频道或成员筛选语音统计。

#### Scenario: 按频道筛选

- **WHEN** 管理员请求语音统计并传入 `channel_id`
- **THEN** 总计、每日趋势、频道排行、Top 用户与峰值仅基于该频道会话

#### Scenario: 按成员筛选

- **WHEN** 管理员请求语音统计并传入 `user_id`
- **THEN** 仅统计该成员在服务器语音频道的会话

#### Scenario: 组合筛选

- **WHEN** 同时传入 `channel_id` 与 `user_id`
- **THEN** 返回同时满足两个条件的会话聚合

#### Scenario: 无匹配

- **WHEN** 筛选条件没有匹配会话
- **THEN** 返回 0 总计、0 峰值与空列表，不报错

#### Scenario: 权限

- **WHEN** 非管理员请求筛选后的统计
- **THEN** 返回 403

#### Scenario: 客户端下钻

- **WHEN** 管理员点击语音卡片中的频道或用户行
- **THEN** 应用筛选并重新加载统计，显示可清除的筛选 Chip
