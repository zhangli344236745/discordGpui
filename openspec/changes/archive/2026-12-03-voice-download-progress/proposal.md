# Proposal

## Why

语音下载目前一次性读取全部字节，只有“正在下载”提示，无法看到进度或取消大文件。

## What Changes

- 下载改为分块读取并实时统计已下载字节与 Content-Length。
- 提示条显示百分比（未知长度时显示 KB）。
- 提示条新增「取消」，取消后中止读取并清理状态。
- 同一时间只允许一个语音下载；新下载会取消旧任务。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音下载进度与取消。

## Impact

- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
