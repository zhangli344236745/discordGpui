# Spec Delta

## ADDED Requirements

### Requirement: 消息翻译

消息 SHALL 支持通过可配置翻译服务转换为当前界面语言，并缓存译文。

#### Scenario: 翻译频道消息

- **WHEN** 用户在消息菜单选择「翻译消息」
- **THEN** 调用翻译服务并在正文下方显示译文

#### Scenario: 缓存命中

- **WHEN** 同一消息再次翻译为同一语言
- **THEN** 直接返回缓存，不重复调用

#### Scenario: 私信与群组

- **WHEN** 翻译私信或群组消息
- **THEN** 与频道行为一致并广播更新

#### Scenario: 未配置

- **WHEN** 缺少翻译服务配置
- **THEN** 返回 501，客户端提示未配置

#### Scenario: 空消息

- **WHEN** 消息没有文本
- **THEN** 菜单不显示翻译入口

#### Scenario: 越权

- **WHEN** 用户无权访问消息
- **THEN** 返回 404
