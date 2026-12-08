# Spec Delta

## ADDED Requirements

### Requirement: 屏幕共享帧率

系统 SHALL 提供 10、15、30fps 三档屏幕共享帧率。

#### Scenario: 选择帧率

- **WHEN** 用户选择帧率档位
- **THEN** 原生采集间隔与发布编码帧率使用该档位

#### Scenario: 持久化

- **WHEN** 用户重新加入语音或重启客户端
- **THEN** 恢复上次选择的帧率

#### Scenario: 采集与编码一致

- **WHEN** 共享以 30fps 开始
- **THEN** 采集与编码上限均为 30fps

#### Scenario: 弱网降档

- **WHEN** 网络质量下降
- **THEN** 降低码率但保持所选帧率上限

### Requirement: 共享系统音频

系统 SHALL 支持在屏幕共享时同时发送系统音频。

#### Scenario: 开启系统音频

- **WHEN** 用户开启共享系统音频并开始共享
- **THEN** 发布独立的屏幕共享音频轨道

#### Scenario: 音频格式

- **WHEN** 系统音频开始采集
- **THEN** 以 48kHz 立体声 PCM 切成 10ms 帧发送

#### Scenario: 排除自身

- **WHEN** 客户端自身播放声音
- **THEN** 系统音频采集排除本进程输出

#### Scenario: 停止共享

- **WHEN** 用户停止或暂停共享
- **THEN** 同时取消视频与系统音频轨道

#### Scenario: 音频不可用

- **WHEN** 平台不支持或系统拒绝音频采集
- **THEN** 回退为纯视频共享，视频不受影响

#### Scenario: 弱网重发

- **WHEN** 视频因弱网重新发布
- **THEN** 系统音频轨道保持发布
