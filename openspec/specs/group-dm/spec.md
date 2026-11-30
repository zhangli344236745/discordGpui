# group-dm Specification

## Purpose

定义多人私信 v1：创建、列表/未读、文本消息、已读、typing 与历史分页，并与现有 1:1 私信共存。

## Requirements

### Requirement: 创建群组私信

系统 SHALL 允许用户选择 1–9 位成员创建群组（总人数 ≤10）；名称可空，空时自动生成。
创建后 MUST 向所有成员推送 `GROUP_DM_CREATE`。

#### Scenario: 创建成功

- **WHEN** 用户选择两位好友并创建
- **THEN** 返回群 id、成员列表与名称，三位成员都能在列表看到该群

#### Scenario: 无成员

- **WHEN** 未选择成员
- **THEN** 返回 400，不创建

#### Scenario: 超过上限

- **WHEN** 选择超过 9 位成员
- **THEN** 返回 400

#### Scenario: 非法成员

- **WHEN** member_ids 含不存在的用户
- **THEN** 返回 400

### Requirement: 群组列表与未读

系统 SHALL 返回当前用户的群组列表，含成员、未读数与最近消息摘要。

#### Scenario: 未读计数

- **WHEN** 其他成员发送一条消息且用户尚未读取
- **THEN** 列表 `unread` 增加，最近消息更新

#### Scenario: 标记已读

- **WHEN** 客户端调用 read（可指定 last_read_message_id）
- **THEN** 未读归零，后续消息重新计数

#### Scenario: 非成员

- **WHEN** 非成员请求群列表或消息
- **THEN** 返回 404

### Requirement: 群组文本消息

系统 SHALL 支持群组文本消息的发送与分页；`client_nonce` MUST 幂等，发送 MUST 受用户限流。

#### Scenario: 发送与回显

- **WHEN** 成员发送文本
- **THEN** 返回消息并推送给所有成员，发送者已读位置前移

#### Scenario: 幂等重试

- **WHEN** 同一 nonce 再次提交
- **THEN** 返回已有消息，不重复创建

#### Scenario: 历史分页

- **WHEN** 使用 before 拉取
- **THEN** 返回上一页并给出 `has_more`

### Requirement: 群组正在输入

系统 SHALL 向群内其他成员广播 typing，事件不持久化。

#### Scenario: 输入提示

- **WHEN** 成员在群内输入
- **THEN** 其他在线成员收到 `TYPING_START`，客户端仅当前群展示
