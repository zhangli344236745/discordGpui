# Proposal

## Why

语音频道默认继承系统音频处理，但用户无法在客户端关闭或重新开启降噪；嘈杂环境与音乐场景需求相反。

## What Changes

- 新增「噪音抑制」偏好，默认开启并本地持久化。
- 语音引擎新增 `SetNoiseSuppression` 命令，调用 LiveKit 音频处理配置。
- 加入语音时按偏好初始化；切换开关实时生效。
- 设置页新增降噪开关与说明。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：噪音抑制开关。

## Impact

- **服务端**：无接口变化。
- **客户端**：`voice/mod.rs`、`data/persist.rs`、`app.rs`、`ui/settings/pages.rs`。
- **验证**：cargo test、build-voice、client-e2e、pytest、`openspec validate --all --strict`。
