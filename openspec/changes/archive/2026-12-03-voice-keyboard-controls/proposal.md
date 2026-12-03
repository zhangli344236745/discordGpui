# Proposal

## Why

语音消息目前只能鼠标操作，键盘用户无法播放、定位或回到开头，存在可访问性差距。

## What Changes

- 点击语音卡片后将其设为键盘目标并把焦点交给应用根元素。
- 空格播放/暂停；左右方向键 ±5 秒；Home/End 跳到开头/结尾。
- 键盘目标卡片显示强调边框。
- 输入框聚焦时不拦截空格与方向键，避免影响输入。
- 切换会话时清除键盘目标。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-media`：语音消息键盘无障碍。

## Impact

- **客户端**：`app.rs`、`ui/chat/messages.rs`。
- **验证**：cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
