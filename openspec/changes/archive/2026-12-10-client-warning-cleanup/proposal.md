# Proposal

## Why

客户端默认构建存在未使用导入、变量、字段与函数告警；商用基线应保持干净构建，避免真实问题被噪声掩盖。

## What Changes

- 清理未使用导入、可变绑定与变量。
- 移除未读字段 `VoiceUploadState.done` 与 `DiscoverPreviewMessage.created_at`。
- 删除设置页未使用的 `app_permission_label`。
- 对仅在语音特性/测试中使用的函数加条件 `allow(dead_code)`，保持功能构建无告警。
- 目标：`cargo check` 默认构建零告警。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：客户端干净构建。

## Impact

- **客户端**：`voice/record.rs`、`voice/mic_test.rs`、`voice/mod.rs`、`ui/sound.rs`、`ui/settings/pages.rs`、`app.rs`、`data/models.rs`、`native/screen_capture.mm`。
- **服务端**：无变更。
- **验证**：`cargo check`、`cargo test`、`build-voice`、`client-e2e.sh`、`openspec validate --all --strict`。
