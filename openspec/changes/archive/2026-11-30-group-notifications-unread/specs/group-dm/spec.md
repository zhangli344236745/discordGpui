# Spec Delta

## ADDED Requirements

### Requirement: 群消息通知

群消息 SHALL 为除作者外的成员创建通知，目标指向该群；点击通知 MUST 打开对应群聊。

#### Scenario: 新群消息

- **WHEN** 成员向群发送消息
- **THEN** 其他成员收到 `target_kind=group` 的通知，正文含作者与内容摘要

#### Scenario: 点击通知

- **WHEN** 用户点击群通知
- **THEN** 客户端切到该群并加载最近消息

#### Scenario: 自己发送

- **WHEN** 作者发送消息
- **THEN** 不为自己创建通知

### Requirement: 精确未读校准

客户端 SHALL 在收到非当前群消息时拉取单群摘要，用服务端未读覆盖本地值；MUST NOT 仅本地累加。

#### Scenario: 后台收到消息

- **WHEN** 用户不在该群，收到新消息事件
- **THEN** 客户端请求 `GET /group-dms/{id}` 并更新未读与最近消息

#### Scenario: 打开群

- **WHEN** 用户打开群
- **THEN** 调用 read 后摘要未读为 0

#### Scenario: 校准失败

- **WHEN** 摘要请求失败
- **THEN** 保留现有列表数据，不显示错误弹窗
