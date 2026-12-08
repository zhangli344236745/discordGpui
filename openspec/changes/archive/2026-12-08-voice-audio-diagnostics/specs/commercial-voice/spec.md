# Spec Delta

## ADDED Requirements

### Requirement: 音频处理开关

系统 SHALL 支持回声消除、噪音抑制与自动增益三项开关，并持久化用户选择。

#### Scenario: 默认开启

- **WHEN** 用户首次加入语音
- **THEN** 三项音频处理默认开启

#### Scenario: 切换即时生效

- **WHEN** 用户切换任一音频处理开关
- **THEN** 新配置立即下发语音引擎，无需重新加入

#### Scenario: 重连恢复

- **WHEN** 语音断线重连
- **THEN** 客户端重新下发已保存的三项开关

#### Scenario: 硬件优先

- **WHEN** 系统提供硬件音频处理
- **THEN** 优先使用硬件，否则回退软件处理

#### Scenario: 状态展示

- **WHEN** 引擎完成配置
- **THEN** 设置页显示每项当前为硬件、软件或关闭

### Requirement: 语音连接诊断

系统 SHALL 在语音连接期间周期性采集并展示连接质量。

#### Scenario: 周期采样

- **WHEN** 语音已连接
- **THEN** 每 5 秒采集 RTT、音频丢包率、抖动、上下行码率

#### Scenario: 面板展示

- **WHEN** 收到诊断快照
- **THEN** 语音房间面板显示延迟、丢包、抖动与码率

#### Scenario: 首次采样

- **WHEN** 尚未积累足够的字节差分
- **THEN** 码率显示 0，不出现异常峰值

#### Scenario: 统计未就绪

- **WHEN** 丢包计数为负或总包数为 0
- **THEN** 丢包率按 0 处理

#### Scenario: 断开清理

- **WHEN** 用户离开或语音连接失败
- **THEN** 清空诊断与音频处理状态
