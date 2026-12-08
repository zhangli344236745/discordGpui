# Proposal

## Why

屏幕共享只能整屏或整窗口，用户无法只共享文档的一部分、代码区域或演示窗口中的某个区块；共享整屏还会暴露无关内容。

## What Changes

- 新增共享区域选择器：在实时本端画面预览上拖拽矩形。
- 应用选区后重启采集，仅发布选区画面。
- 支持恢复整屏；新目标或停止共享时清空区域。
- 裁剪按偶数对齐，保证 YUV420 编码有效。
- 语音面板新增「区域」入口，当前已选区域高亮。
- 补充区域归一化、裁剪矩形与调试参数的单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：屏幕共享区域裁剪。

## Impact

- **客户端**：`src/voice/screen.rs`、`src/voice/mod.rs`、`src/app.rs`、`src/ui/screen_region_picker.rs`、`src/ui/voice_room.rs`、`src/ui/mod.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/voice-e2e.sh`（含区域与选择器渲染）、`scripts/client-e2e.sh`、`openspec validate --all --strict`。
