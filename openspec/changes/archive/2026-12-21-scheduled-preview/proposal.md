# Proposal

## Why

定时消息浮层的待发送列表只显示纯文本截断；仅含附件的定时消息显示为空白，带附件的文本消息也看不出附件数量。

## What Changes

- 新增待发送摘要纯函数（中英文）：空文本但有附件显示附件数量；有文本时截断 28 字并追加附件数量；无文本无附件显示空消息占位。
- 定时消息浮层待发送列表改用该摘要函数。
- 更新 OpenSpec 与 roadmap，并补充纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `scheduled-messages`：待发送定时消息摘要显示附件数量与附件空文本回退。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/chat/schedule_dialog.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
