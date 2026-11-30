# Proposal

## Why

语音频道的静音、移出、关闭摄像头与停止共享属于服务器治理操作，但不会写入审核日志，管理员事后无法追溯谁在何时操作了谁。

## What Changes

- 新增审核类型 `voice`。
- 语音治理接口成功后写入 `audit_entries`：操作者、目标、动作描述。
- 动作覆盖 `mute`、`unmute`、`remove`、`camera_off`、`camera_on`、`screen_off`、`screen_on`。
- 审计日志沿用现有服务器审核页与筛选接口，无需新 UI。

**BREAKING**：无。仅新增日志记录。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-voice`：语音治理审计。

## Impact

- **后端**：`services/audit.py`、`api/v1/voice.py`。
- **验证**：pytest、ruff。
