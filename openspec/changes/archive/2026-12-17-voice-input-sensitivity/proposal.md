# Proposal

## Why

语音输入目前只有输入音量增益，没有可调的输入灵敏度或语音活动判定：麦克风测试只显示原始电平，语音消息录音即使完全没有检测到人声也会照常提示完成。

## What Changes

- 偏好新增 `input_sensitivity`（0–100，默认 50），设置页「语音输入」提供输入灵敏度调节并持久化。
- 新增语音活动判定：按灵敏度映射输入电平门限，判断当前麦克风电平是否达到语音门限。
- 麦克风测试电平条区分门限以下/以上段落，并显示灵敏度门限与实时「检测到语音 / 环境安静」状态。
- 语音消息录制期间按灵敏度标记是否检测到语音；预览区显示「未检测到语音」提示，并在录音完成提示中引导提高灵敏度。
- 更新 OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：输入灵敏度持久化、门限判定与麦克风测试/语音消息录制 VAD 提示。

## Impact

- **服务端**：无接口变更。
- **客户端**：`voice/vad.rs`、`voice/mod.rs`、`data/persist.rs`、`app.rs`、`ui/settings/pages.rs`、`ui/chat/composer.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
