# Spec Delta

## ADDED Requirements

### Requirement: 语音最近会话

服务器语音统计 SHALL 返回最近会话明细。

#### Scenario: 返回明细

- **WHEN** 管理员请求语音统计
- **THEN** 返回按离开时间倒序的最近 20 条会话，含用户、频道、加入/离开时间与时长

#### Scenario: 筛选联动

- **WHEN** 请求带有 `channel_id` 或 `user_id`
- **THEN** 最近会话只包含匹配的会话

#### Scenario: 用户已删除

- **WHEN** 会话对应用户已不存在
- **THEN** 使用用户 ID 作为显示名

#### Scenario: 频道已删除

- **WHEN** 会话对应频道已不存在
- **THEN** 使用频道 ID 作为频道名

#### Scenario: 空数据

- **WHEN** 期间没有会话
- **THEN** 最近会话为空列表，设置页显示空状态

#### Scenario: 客户端展示

- **WHEN** 管理员打开语音使用卡片
- **THEN** 在 Top 用户下方看到最近会话列表
