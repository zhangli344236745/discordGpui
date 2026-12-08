# Proposal

## Why

语音链路目前只有噪音抑制开关，缺少回声消除与自动增益；设置页的输入/输出音量只是展示值，用户无法判断实际生效的音频处理方式。同时，语音房间没有延迟、丢包、抖动与码率等连接诊断，网络问题只能靠“听感”猜测。

## What Changes

- 新增回声消除、自动增益开关，与噪音抑制一起下发语音引擎，并持久化到用户偏好。
- 引擎上报当前音频处理方式（硬件/软件/关闭），设置页展示。
- 语音引擎每 5 秒采样 RTC 统计：RTT、音频丢包率、抖动、上下行码率。
- 语音房间面板展示诊断行；断开或失败时清理。
- 补充丢包率与码率计算的纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：音频处理开关与连接诊断。

## Impact

- **客户端**：`src/voice/mod.rs`、`src/app.rs`、`src/data/persist.rs`、`src/ui/settings/pages.rs`、`src/ui/voice_room.rs`。
- **服务端**：无接口与数据库变更。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`、`openspec validate --all --strict`。
