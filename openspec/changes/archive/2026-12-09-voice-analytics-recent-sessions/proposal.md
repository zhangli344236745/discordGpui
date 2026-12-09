# Proposal

## Why

管理员看到语音统计后仍无法核对具体是谁、在哪个频道、什么时间参与的会话；审计与异常排查需要可读的最近会话明细。

## What Changes

- 语音统计接口新增 `recent_sessions`（最近 20 条，按离开时间倒序），含：
  - 会话 ID、用户 ID 与显示名、频道 ID 与名称；
  - 加入/离开时间、时长。
- 复用当前 `days`、`channel_id`、`user_id` 筛选与 `MANAGE_SERVER` 权限。
- 设置页语音卡片新增「最近会话」列表：用户名、频道、时长、日期。
- 无会话时显示空状态；不影响总计、排行与 CSV。
- 补充接口测试与 i18n 文案。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音统计增加最近会话明细。

## Impact

- **服务端**：`api/v1/voice.py`、pytest。
- **客户端**：`net/dto.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **接口**：additive，仅新增响应字段。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
