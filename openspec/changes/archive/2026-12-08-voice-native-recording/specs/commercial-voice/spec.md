# Spec Delta

## ADDED Requirements

### Requirement: 语音消息原生录制

macOS 构建 SHALL 在应用进程内采集语音消息，再通过文件转换生成 Ogg Opus。

#### Scenario: 开始录制

- **WHEN** 用户开始录制语音消息
- **THEN** 应用原生采集麦克风并写入临时 WAV

#### Scenario: 实时电平

- **WHEN** 原生采集产生音频帧
- **THEN** 界面继续显示实时电平

#### Scenario: 停止转换

- **WHEN** 用户停止录音
- **THEN** ffmpeg 只读取 WAV 并转换为 Ogg Opus，不访问麦克风

#### Scenario: 预览就绪

- **WHEN** 转换成功
- **THEN** 生成波形与预览草稿，可试听、删除或发送

#### Scenario: 转换失败

- **WHEN** ffmpeg 转换失败或结果为空
- **THEN** 删除临时文件并提示失败，不生成草稿

#### Scenario: 取消录制

- **WHEN** 用户取消录制
- **THEN** 停止采集并删除临时 WAV

#### Scenario: 回退

- **WHEN** 非 macOS 或未启用 voice feature
- **THEN** 仍使用 ffmpeg 直接录制，流程不变

#### Scenario: 打包 App

- **WHEN** 在打包 App 中录制语音消息
- **THEN** 原生授权可完成采集并产出可上传的 Ogg
