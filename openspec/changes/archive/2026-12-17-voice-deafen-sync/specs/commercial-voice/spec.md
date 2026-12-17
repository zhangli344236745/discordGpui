# Spec Delta

## ADDED Requirements

### Requirement: Deafen 真实静音与同步

系统 SHALL 让 Deafen 真正静音所有远端音频并向服务端同步状态。

#### Scenario: 开启 Deafen

- **WHEN** 用户在语音房间或通话中关闭耳机（Deafen）
- **THEN** 所有已订阅远端音频轨道停止播放，之后新订阅的远端音频保持禁用

#### Scenario: 关闭 Deafen

- **WHEN** 用户重新开启耳机
- **THEN** 未被逐用户本地静音的远端音频恢复播放，本地静音的参与者保持静音

#### Scenario: Deafen 期间切换本地静音

- **WHEN** Deafen 开启时用户静音或取消静音某个参与者
- **THEN** 本地静音集合更新但不会漏出声音；Deafen 关闭后按最新集合恢复

#### Scenario: 引擎启动与重连

- **WHEN** 语音引擎在已保存 Deafen 偏好的情况下启动或重连
- **THEN** 初始远端音频即按 Deafen 状态禁用，无需用户再次点击

#### Scenario: 语音频道同步

- **WHEN** 客户端通过 `PUT /voice/{room}/me` 上报 `deaf`
- **THEN** 服务器保存并在参与者列表、实时更新与后续查询中返回 `deaf`

#### Scenario: 群组与私信通话同步

- **WHEN** 私信通话或群组通话参与者在 Deafen 状态变化后上报
- **THEN** 对应通话参与者接口返回最新 `deaf` 状态

#### Scenario: 参与者显示

- **WHEN** 语音房间或群组通话参与者已 Deafen
- **THEN** 参与者行显示耳机关闭图标；本人行反映本端 Deafen 状态

#### Scenario: 离线回退

- **WHEN** 离线模式下切换 Deafen
- **THEN** 本地偏好与图标立即更新，网络恢复后同步服务端
