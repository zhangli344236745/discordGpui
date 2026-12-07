# Proposal

## Why

自动转写难免出现专有名词与人名错误，作者无法修正；语音消息也没有显式收藏入口，只能走通用消息菜单。

## What Changes

- 新增 `PUT /messages/{id}/transcript`，作者或有 `MANAGE_MESSAGES` 权限者可编辑语音转写。
- 编辑后版本号递增、写入编辑时间并广播 `MESSAGE_UPDATE`。
- 客户端语音卡片新增「收藏」按钮。
- 转写文本旁新增「编辑」入口，支持保存/取消，回车保存。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音转写编辑与收藏入口。

## Impact

- **服务端**：`schemas/message.py`、`api/v1/messages.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/chat/messages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
