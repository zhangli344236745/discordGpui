# Spec Delta

## ADDED Requirements

### Requirement: 自定义状态

用户 SHALL 能设置或清除自定义状态，最长 128 字；好友列表、成员列表与资料卡 MUST 展示该状态，实时事件 MUST 更新已加载的好友与成员。

#### Scenario: 设置状态

- **WHEN** 用户在账户设置填写自定义状态并保存
- **THEN** `PATCH /users/@me` 保存，重新获取资料返回相同文本

#### Scenario: 清除状态

- **WHEN** 用户提交空白状态
- **THEN** 服务端保存为空串，展示回退到原有在线文案

#### Scenario: 好友列表

- **WHEN** 好友设置了自定义状态
- **THEN** 好友列表该行显示状态文本

#### Scenario: 成员列表

- **WHEN** 成员设置了自定义状态
- **THEN** 成员列表该行显示状态文本而非默认「正在使用 GPUI Kit」

#### Scenario: 资料卡

- **WHEN** 打开好友或成员资料卡
- **THEN** 优先显示自定义状态

#### Scenario: 实时更新

- **WHEN** 好友修改状态或资料
- **THEN** 客户端收到 `PRESENCE_UPDATE` 并更新好友/成员展示

#### Scenario: 离线回退

- **WHEN** 用户没有自定义状态
- **THEN** 在线显示「正在使用 GPUI Kit」，离线显示「离线」
