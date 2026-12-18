# Spec Delta

## ADDED Requirements

### Requirement: 消息提醒通知直达原消息

服务端到期提醒通知 SHALL 携带原消息定位信息，客户端点击通知后 SHALL 打开目标会话并定位高亮原消息。

#### Scenario: 到期提醒通知目标

- **WHEN** 后台投递一条频道/私信/群组消息提醒
- **THEN** 通知 `kind=reminder`、`target_kind=reminder`，`target_id` 包含会话类型、会话 ID 与原消息 ID

#### Scenario: 点击定位已加载消息

- **WHEN** 用户点击提醒通知且目标会话已包含原消息
- **THEN** 客户端打开对应频道/私信/群组，滚动到该消息并高亮

#### Scenario: 点击定位未加载消息

- **WHEN** 目标消息尚未在当前窗口中
- **THEN** 客户端设置待定位并按需加载更早消息，加载到后滚动高亮；没有更早消息时停止加载

#### Scenario: 旧通知兼容

- **WHEN** 通知仍是旧 `target_kind=channel/dm/group` 或无原消息 ID
- **THEN** 按原有逻辑打开目标会话，不尝试消息定位，不报错
