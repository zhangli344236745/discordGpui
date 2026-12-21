# Proposal

## Why

待发送的定时消息只能取消后重新创建，正文写错时无法直接修改，重新创建还会丢失原有排期与附件。

## What Changes

- 服务端新增 `PATCH /scheduled-messages/{id}`，允许作者修改仍为 pending 的定时消息正文；空正文但保留附件时允许，正文与附件均为空返回 400，非本人/不存在返回 404，非 pending 返回 409。
- 客户端定时消息浮层为每个待发送项新增「编辑」：展开编辑输入框回填当前正文，支持保存与取消；保存后调用 PATCH、提示并刷新列表。
- 更新 `docs/backend-api.md`、OpenSpec 与 roadmap，并补充后端测试与纯函数测试（空正文校验）。

## Capabilities

（无新增）

### Modified Capabilities

- `scheduled-messages`：待发送定时消息正文编辑。

## Impact

- **服务端**：`api/v1/scheduled.py`、`schemas`（内联模型）、后端测试。
- **客户端**：`net/api.rs`、`app.rs`、`ui/chat/schedule_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
