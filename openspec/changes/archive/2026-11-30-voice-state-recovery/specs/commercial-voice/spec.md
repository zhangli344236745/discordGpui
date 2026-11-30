# Spec Delta

## ADDED Requirements

### Requirement: 语音状态断线补偿

语音引擎或网关重连后，客户端 MUST 重新校准语音参与者与治理权限，避免展示过期状态。

#### Scenario: 语音引擎重连

- **WHEN** 客户端收到语音引擎 `Reconnected`
- **THEN** 调用语音状态校准，重新拉取参与者与权限

#### Scenario: 网关恢复

- **WHEN** 网关重连收到 `READY`（含 gap）
- **THEN** 沿用同一校准路径刷新语音房间

#### Scenario: 未加入语音

- **WHEN** 重连时本地没有语音频道
- **THEN** 不发起语音请求，不影响其他同步

#### Scenario: 刷新失败

- **WHEN** 参与者或权限请求失败
- **THEN** 保留现有状态，不弹出阻断性错误
