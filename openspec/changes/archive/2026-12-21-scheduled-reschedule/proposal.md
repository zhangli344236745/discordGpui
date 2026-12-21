# Proposal

## Why

待发送定时消息修改正文后仍无法调整发送时间；服务端 PATCH 只接受正文，用户想改期只能取消重建。

## What Changes

- 服务端 `PATCH /scheduled-messages/{id}` 的 `ScheduledPatch` 新增可选 `send_at`，复用创建时「至少 10 秒后、不超过 30 天」校验；非法返回 400，成功更新并返回新时间。
- 客户端编辑面板新增「提前 10 分钟 / 延后 10 分钟」按钮：调用 PATCH `send_at` 调整当前消息发送时间，成功后刷新列表并提示，失败保留编辑态并写提示。
- 补充后端 400/成功测试、客户端结果文案纯函数测试、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `scheduled-messages`：编辑待发送定时消息的发送时间（±10 分钟）。

## Impact

- **服务端**：`api/v1/scheduled.py`、后端测试。
- **客户端**：`net/api.rs`、`app.rs`、`ui/chat/schedule_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
