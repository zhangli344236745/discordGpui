# Proposal

## Why

语音统计卡片只展示最近 20 条会话，管理员无法继续查看更早的记录；审计与异常排查需要可分页的会话明细。

## What Changes

- 新增 `GET /servers/{id}/voice/analytics/sessions`：
  - 支持 `days`、`channel_id`、`user_id` 筛选；
  - 支持 `limit`（1–50，默认 20）与 `offset` 分页；
  - 返回 `total`、`limit`、`offset` 与 `items`。
- 复用统计中的会话字段、用户名/频道名解析与 `MANAGE_SERVER` 权限。
- 设置页「最近会话」改为可加载更多：显示已加载条数与总数，点击继续追加。
- 切换时间范围、频道/成员筛选或服务器时重置分页。
- 补充分页、筛选与空数据测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音会话明细支持分页加载。

## Impact

- **服务端**：`api/v1/voice.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **接口**：新增只读接口，additive。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
