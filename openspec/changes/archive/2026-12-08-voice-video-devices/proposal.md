# Proposal

## Why

摄像头目前固定使用系统默认设备与 1280×720 预设，码率也不随分辨率变化；用户无法在同一台机器有多台摄像头时选择设备，也无法控制画质。本端预览没有镜像，自拍时方向与常见视频软件相反。

## What Changes

- macOS 原生层增加摄像头枚举与按 `uniqueID` 启动。
- 新增 480p / 720p / 1080p 三档画质，切换时重建采集与发布。
- 摄像头码率与帧率随分辨率、弱网档位计算。
- 原生层返回实际生效分辨率；预设不可用时自动回退并如实展示。
- 本端摄像头预览水平镜像。
- 摄像头选择与画质持久化，重连后自动恢复。
- 设置页新增摄像头设备与画质入口。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：摄像头设备、画质与预览镜像。

## Impact

- **客户端**：`native/camera_capture.*`、`src/voice/camera.rs`、`src/voice/mod.rs`、`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/voice-e2e.sh`、`scripts/client-e2e.sh`、`openspec validate --all --strict`。
