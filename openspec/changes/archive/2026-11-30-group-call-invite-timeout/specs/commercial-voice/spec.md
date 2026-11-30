# Spec Delta

## MODIFIED Requirements

### Requirement: 群通话来电邀请

客户端 SHALL 在其他群发起通话时显示邀请浮层并播放铃声（免打扰除外）；加入 MUST 进入群并加入通话；45 秒未响应 MUST 自动忽略并记录超时。

#### Scenario: 收到邀请

- **WHEN** 用户不在该群，收到 `GROUP_CALL_START`
- **THEN** 右上角显示发起人、群名、人数与 45 秒倒计时，非免打扰时播放铃声

#### Scenario: 加入

- **WHEN** 用户点击「加入」
- **THEN** 打开群聊并连接到通话，铃声停止，服务端邀请标记 accepted

#### Scenario: 忽略

- **WHEN** 用户点击「忽略」
- **THEN** 浮层与铃声关闭，服务端记录 declined，通话不变

#### Scenario: 超时

- **WHEN** 倒计时归零仍未操作
- **THEN** 浮层与铃声自动关闭，服务端记录 timeout

#### Scenario: 通话结束

- **WHEN** 收到同一 call 的 `GROUP_CALL_END`
- **THEN** 邀请自动关闭

#### Scenario: 打开对应群

- **WHEN** 用户手动打开有邀请的群
- **THEN** 邀请与铃声清除，标题栏显示通话状态
