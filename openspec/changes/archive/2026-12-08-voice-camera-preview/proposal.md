# Proposal

## Why

用户只能在加入语音并开启摄像头后看到自己，设备选错、权限被拒绝或画质不合适时已经进入房间，影响他人。需要在加入语音前独立预览摄像头。

## What Changes

- 新增不依赖语音房间的摄像头预览会话：仅采集与本地渲染，不发布轨道。
- 设置页「摄像头」新增预览入口，弹层显示实时画面、设备、画质与实际分辨率。
- 预览中可切换摄像头与画质，切换后自动重启采集。
- 加入语音时自动关闭独立预览，避免同一摄像头双会话。
- 语音进行中打开预览会提示改用语音房间。
- 预览帧节流到约 15fps，并做本端水平镜像。
- client-e2e 增加预览场景。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：加入前摄像头预览。

## Impact

- **客户端**：`src/voice/camera.rs`、`src/voice/mod.rs`、`src/app.rs`、`src/ui/camera_preview.rs`、`src/ui/settings/pages.rs`、`src/ui/mod.rs`、`scripts/client-e2e.sh`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（预览帧）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
