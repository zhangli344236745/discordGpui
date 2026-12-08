# Proposal

## Why

语音房间的视频区固定两列、最多 6 路，画面多时需要频繁滚动或看不到参与者；聚焦画面只能在 220px 高度内查看，无法全屏；聚焦远端画面时也看不到自己的摄像头预览。

## What Changes

- 语音房间视频网格按画面数量自适应列数（1 / 2 / 3 / 4 列）与单格高度，上限提升到 9 路。
- 聚焦画面支持全屏覆盖整个应用窗口，`F` 切换、`Esc` 或「还原」退出。
- 聚焦远端画面时叠加本端摄像头画中画，点击可切换到本端画面。
- 全屏层同样显示本端画中画。
- 退出/离开/画面消失时自动清理全屏状态。
- 补充网格列数与高度计算的单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：视频网格、聚焦与全屏布局。

## Impact

- **客户端**：`src/app.rs`、`src/ui/voice_room.rs`、`src/ui/video_fullscreen.rs`、`src/ui/mod.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`（含全屏渲染）、`openspec validate --all --strict`。
