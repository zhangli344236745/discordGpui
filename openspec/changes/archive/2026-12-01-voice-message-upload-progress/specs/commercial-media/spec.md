# Spec Delta

## ADDED Requirements

### Requirement: 语音消息上传进度

语音消息上传 SHALL 显示真实字节进度并允许取消；取消或失败 MUST 保留录音预览。

#### Scenario: 显示进度

- **WHEN** 用户发送语音预览
- **THEN** 输入栏显示上传百分比与进度条

#### Scenario: 取消上传

- **WHEN** 用户在上传中点击取消
- **THEN** 停止分片上传并清理服务端任务

#### Scenario: 取消后保留

- **WHEN** 上传被取消
- **THEN** 录音回到预览状态，可重试或删除

#### Scenario: 上传失败

- **WHEN** 分片或完成请求失败
- **THEN** 提示错误并保留录音，不发送消息

#### Scenario: 成功清理

- **WHEN** 上传与消息发送成功
- **THEN** 删除临时录音文件
