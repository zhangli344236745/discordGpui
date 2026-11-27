# Spec Delta

## ADDED Requirements

### Requirement: 私信正在输入

私信 SHALL 在对方输入时显示「正在输入」；只有会话双方能收到该事件，自己的输入不显示。

#### Scenario: 对方输入

- **WHEN** A 在私信中输入文字
- **THEN** B 当前打开该私信时显示「A 正在输入…」

#### Scenario: 非当前会话

- **WHEN** 收到其他私信的 typing 事件
- **THEN** 不改变当前会话的提示

#### Scenario: 非成员

- **WHEN** 非会话成员调用 typing 接口
- **THEN** 返回 404，不广播

#### Scenario: 自己

- **WHEN** 客户端收到自己触发的 typing
- **THEN** 忽略，不显示提示
