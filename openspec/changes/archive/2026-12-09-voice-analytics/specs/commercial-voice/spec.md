# Spec Delta

## ADDED Requirements

### Requirement: 语音使用统计

服务器 SHALL 记录语音频道会话并提供管理员统计。

#### Scenario: 加入与离开

- **WHEN** 用户加入并离开语音频道
- **THEN** 写入一条含加入/离开时间与时长的会话记录

#### Scenario: Webhook 关闭

- **WHEN** LiveKit 上报参与者离开或房间结束
- **THEN** 为对应参与者补写会话记录

#### Scenario: 统计接口

- **WHEN** 管理员请求近 N 天语音统计
- **THEN** 返回总时长、会话数、独立用户、平均时长、每日趋势与频道排行

#### Scenario: 权限

- **WHEN** 非管理员请求统计
- **THEN** 返回 403

#### Scenario: 设置页展示

- **WHEN** 管理员打开服务器设置「增长」页
- **THEN** 显示语音使用卡片与 7/30/90 天切换

#### Scenario: 空数据

- **WHEN** 期间没有语音会话
- **THEN** 显示空状态，不报错

#### Scenario: 迁移

- **WHEN** 升级数据库
- **THEN** 创建 voice_sessions 并可回滚
