# Proposal

## Why

加入语音前只能检查摄像头，无法确认麦克风权限、输入设备与音量是否正常；用户往往进房后才发现对方听不到自己。

## What Changes

- 设置页新增「麦克风测试」：开始/停止录音、实时电平、峰值与回放。
- 测试默认 10 秒自动结束，可手动提前停止。
- 使用现有 ffmpeg 录音链路，与语音消息共享设备与权限。
- 测试与语音消息录制互斥，避免同时占用输入。
- 关闭设置页时自动结束录音并释放 ffmpeg。
- ffmpeg stderr 纳入错误原因；无法录音时给出明确提示。
- client-e2e 验证测试状态流（开始、计时、停止、错误路径）。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：麦克风测试。

## Impact

- **客户端**：`src/app.rs`、`src/voice/record.rs`、`src/ui/settings/pages.rs`、`scripts/client-e2e.sh`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
