# Spec Delta

## ADDED Requirements

### Requirement: 消息定时提醒

用户 SHALL 能对频道、私信或群组消息设置 1 分钟至 7 天的提醒；到点 MUST 通过通知中心投递；用户 MUST 能查看与取消待处理提醒。

#### Scenario: 创建提醒

- **WHEN** 用户对一条可见消息选择 10 分钟后提醒
- **THEN** 服务端保存提醒并返回提醒时间与消息摘要

#### Scenario: 不可见消息

- **WHEN** 用户对无权查看的消息创建提醒
- **THEN** 返回 404，不创建提醒

#### Scenario: 取消提醒

- **WHEN** 用户取消自己的待处理提醒
- **THEN** 提醒不再投递，列表中消失

#### Scenario: 到期投递

- **WHEN** 后台扫描到 `remind_at` 已到的提醒
- **THEN** 创建 `reminder` 通知并标记已发送，重复扫描不重复投递

#### Scenario: 群组提醒

- **WHEN** 用户对群组消息设置提醒
- **THEN** 到期通知点击后打开对应群组

#### Scenario: 客户端浮层

- **WHEN** 用户打开消息菜单的「提醒我」
- **THEN** 显示 10 分钟/1 小时/明天预设与该消息的待处理提醒

#### Scenario: 离线

- **WHEN** 离线状态尝试设置提醒
- **THEN** 客户端提示无法设置，不发送请求
