# Proposal

## Why

语音频道只能加入语音，不能查看或发送文字；加入语音后也无法回顾自己何时加入、停留了多久。用户需要一个和语音房间并列的文字区域与本地会话记录。

## What Changes

- 服务端允许语音与 Stage 频道接收普通文字消息（与文本频道一致的权限与审核）。
- 点击语音频道时同时打开该频道的聊天，并加入/离开语音。
- 聊天头部按频道类型显示语音/Stage 图标。
- 新增语音频道本地会话记录：加入时间、停留时长，最多 30 条。
- 语音/Stage 频道聊天头部新增「语音记录」入口，展示当前频道记录与进行中的会话。
- 记录只保存在本机；支持按频道清空。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音频道文字聊天与会话记录。

## Impact

- **服务端**：`api/v1/messages.py`、`tests/test_guild.py`。
- **客户端**：`src/app.rs`、`src/ui/channel_sidebar.rs`、`src/ui/chat/header.rs`、`src/ui/voice_history_panel.rs`、`src/ui/mod.rs`、`scripts/voice-e2e.sh`。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/build-voice.sh`、`scripts/voice-e2e.sh`、`scripts/client-e2e.sh`、`openspec validate --all --strict`。
