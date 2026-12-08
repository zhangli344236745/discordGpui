# Spec Delta

## ADDED Requirements

### Requirement: 进程内麦克风测试

macOS 构建 SHALL 在应用进程内采集麦克风用于测试，不依赖外部子进程。

#### Scenario: 开始录音

- **WHEN** 用户点击麦克风测试
- **THEN** 应用直接采集系统默认输入并写入 WAV

#### Scenario: 实时电平

- **WHEN** 采集到音频帧
- **THEN** 原生回调把 0–100 电平送入界面

#### Scenario: 停止收尾

- **WHEN** 测试停止或达到时长上限
- **THEN** 移除音频 tap、停止 engine 并完成 WAV 写入

#### Scenario: 权限失败

- **WHEN** 麦克风未授权或没有输入设备
- **THEN** 返回明确错误，不生成无效结果

#### Scenario: 空录音

- **WHEN** 音频文件过小或时长不足
- **THEN** 删除文件并提示没有录到声音

#### Scenario: 回退

- **WHEN** 非 macOS 或未启用 voice feature
- **THEN** 使用 ffmpeg Recorder 完成同样流程

#### Scenario: 打包 App

- **WHEN** 在打包 App 中运行测试
- **THEN** 使用应用自身授权完成真实录音与回放
