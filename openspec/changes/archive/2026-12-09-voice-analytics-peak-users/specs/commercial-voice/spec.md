# Spec Delta

## ADDED Requirements

### Requirement: 语音峰值与用户排行

服务器语音统计 SHALL 提供峰值并发与 Top 用户。

#### Scenario: 峰值并发

- **WHEN** 管理员请求近 N 天语音统计
- **THEN** 返回该期间同时在线语音人数的峰值

#### Scenario: 交接时刻

- **WHEN** 一名用户离开与另一名用户在同一时间加入
- **THEN** 峰值不把该时刻计为两人同时在线

#### Scenario: Top 用户

- **WHEN** 管理员请求语音统计
- **THEN** 返回按语音时长排序的前 5 名用户及各自会话数与时长

#### Scenario: 用户已删除

- **WHEN** Top 用户对应账号已不存在
- **THEN** 使用用户 ID 作为显示名，不报错

#### Scenario: 空数据

- **WHEN** 期间没有语音会话
- **THEN** 峰值返回 0，Top 用户为空列表

#### Scenario: 客户端展示

- **WHEN** 管理员打开服务器设置「增长」页
- **THEN** 语音卡片显示峰值并发与 Top 用户
