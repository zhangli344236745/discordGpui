# scheduled-messages Specification

## Purpose

让用户为频道、私信与群组预先安排文本消息，并在真正发送前查看或取消这些任务，避免因为时区、值班或离线而错过公告、活动提醒与固定节奏的社区运营消息。

## Requirements

### Requirement: 定时消息

用户 SHALL 能为频道、私信或群组创建未来发送的文本消息，并 SHALL 能查看和取消自己的待发送消息。

#### Scenario: 创建定时消息

- **WHEN** 用户在可发送的会话中创建未来 10 分钟的消息
- **THEN** 记录进入 `pending`，不立即出现在消息列表

#### Scenario: 到点投递

- **WHEN** 到达 `send_at` 且状态仍为 `pending`
- **THEN** 通过正常发送路径投递消息、广播给成员，并标记 `sent`

#### Scenario: 重复投递

- **WHEN** 投递过程中发生重试
- **THEN** 使用固定 client_nonce，不会产生重复消息

#### Scenario: 查看待发送

- **WHEN** 用户打开当前会话的定时消息列表
- **THEN** 只返回自己的 `pending` 项，按发送时间升序

#### Scenario: 取消

- **WHEN** 作者取消自己的待发送消息
- **THEN** 状态变为 `canceled`，到点不再投递

#### Scenario: 越权

- **WHEN** 非作者取消消息，或用户对无权限会话创建定时消息
- **THEN** 返回 404/403，不泄露内容

#### Scenario: 投递失败

- **WHEN** 投递时权限失效、频道被删除或内容被自动审核拦截
- **THEN** 标记 `failed` 并记录原因，其他定时消息继续投递

#### Scenario: 时间范围

- **WHEN** `send_at` 早于 10 秒后或晚于 30 天后
- **THEN** 返回校验错误

#### Scenario: 客户端预设

- **WHEN** 用户在定时弹层选择 10 分钟 / 1 小时 / 明天此时 / 3 天后
- **THEN** 创建对应时间的定时消息并清空输入框

#### Scenario: 离线模式

- **WHEN** 客户端处于离线/演示模式
- **THEN** 不创建定时消息，并提示需要在线连接
