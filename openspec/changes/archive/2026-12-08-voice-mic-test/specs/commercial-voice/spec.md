# Spec Delta

## ADDED Requirements

### Requirement: 麦克风测试

系统 SHALL 允许用户在设置页测试麦克风输入。

#### Scenario: 开始测试

- **WHEN** 用户点击「开始测试」
- **THEN** 开始录音并实时显示电平

#### Scenario: 自动结束

- **WHEN** 录音达到上限（默认 10 秒）
- **THEN** 自动停止并显示时长与峰值

#### Scenario: 手动停止

- **WHEN** 用户再次点击按钮
- **THEN** 立即停止并保留测试结果

#### Scenario: 回放

- **WHEN** 测试完成且用户点击「回放」
- **THEN** 播放本次测试录音

#### Scenario: 权限或设备失败

- **WHEN** 无法采集音频
- **THEN** 显示错误原因，不保留无效结果

#### Scenario: 互斥

- **WHEN** 语音消息正在录制
- **THEN** 麦克风测试不能同时开始，反之亦然

#### Scenario: 离开设置

- **WHEN** 用户关闭设置页
- **THEN** 结束测试录音并释放麦克风

#### Scenario: 开发版权限

- **WHEN** 开发版二进制缺少 TCC 授权
- **THEN** 状态流仍可运行并给出明确的录音失败提示
