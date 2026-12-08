# Design

## 枚举与选择

- 原生层 `dgpu_camera_list` 返回 `(uniqueID, localizedName)`。
- `VoiceCommand::ListCameras` 在语音连接后拉取；客户端保存所选 `uniqueID`。
- `VoiceCommand::SetCameraDevice` 更新选择；若摄像头正在发布，先取消旧轨道再按新设备重建。

## 画质

- `CameraQuality::{Low, Standard, High}` 对应 480p/720p/1080p。
- 原生层通过 `canSetSessionPreset` 选择预设；不可用时回退 720p 或系统默认。
- `commitConfiguration` 后读取 `activeFormat` 尺寸，作为 `NativeVideoSource` 与发布编码的实际分辨率。
- 编码码率 `camera_bitrate(width, height, quality)` 按像素量与弱网档位计算，高清上限 6 Mbps。
- 切换画质时重建采集与发布，避免运行时修改会话预设的不确定性。

## 预览镜像

- 仅在 `spawn_video_pump` 的本端摄像头路径对 BGRA 做逐行水平翻转。
- 发布到远端的帧保持未镜像；屏幕共享不镜像。

## 展示

- 实际分辨率与请求档位不一致时，设置页显示“实际 W×H”。
- 未加入语音时显示“加入语音后可选择”；非 macOS 显示平台限制。

## 取舍

- 暂不做加入语音前的独立摄像头预览。
- 暂不提供帧率单独调节，统一 30fps 上限。
- Windows/Linux 摄像头采集仍待后续 change。
