# Proposal

## Why

批量管理只能复制转写，音频文件仍需逐条保存；归档语音证据或离线备份效率低。

## What Changes

- 语音管理面板新增「打包导出」。
- 选择目录后导出音频文件与 `transcripts.md`。
- 自动调用系统 `zip` 生成压缩包；失败时保留目录。
- 未选择时导出全部语音，选择时只导出选中项。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音附件打包导出。

## Impact

- **服务端**：无接口变化。
- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。
