# Design

## 引擎

`VoiceCommand::SetNoiseSuppression(bool)`：

- 使用 `AudioProcessingOptions { noise_suppression, ..Default }`；
- 桌面端走 WebRTC 软件 APM；
- 失败仅打印日志。

## 客户端

- 偏好 `noise_suppression` 默认 true；
- 加入语音后立即下发当前值；
- 设置页切换实时下发；
- 重连/重启后保持。

## 取舍

- 不提供降噪强度分级；
- 不启用云端 Krisp；
- 回声消除与 AGC 继续保持默认开启。
