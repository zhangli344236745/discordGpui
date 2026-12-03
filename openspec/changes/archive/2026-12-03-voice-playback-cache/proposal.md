# Proposal

## Why

语音每次拖动定位都会重新从 URL 下载音频，长语音或慢网络下定位明显卡顿，也浪费流量。

## What Changes

- 播放前按 URL 计算稳定缓存路径。
- 首次播放下载并写入缓存；之后播放/暂停恢复/拖动定位直接复用本地文件。
- 缓存文件保留在系统临时目录，不再播放后立即删除。
- 不改变 ffplay 定位语义。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音播放缓存。

## Impact

- **客户端**：`ui/sound.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
