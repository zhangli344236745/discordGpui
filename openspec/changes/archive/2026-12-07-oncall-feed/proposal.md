# Proposal

## Why

值班表只能在客户端里看，无法导出到排班系统，也不能订阅到系统日历；运营交接仍靠手工截图。

## What Changes

- 新增值班表 JSON 导出（未来 1–90 天）。
- 新增只读 iCal 订阅：
  - 生成/轮换一次性订阅令牌；
  - `/oncall/{token}.ics` 返回未来 60 天轮班；
  - 撤销后链接立即失效。
- 客户端新增导出 JSON、生成订阅链接、撤销订阅。
- 订阅链接只含只读事件，不含成员隐私信息。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `moderation`：值班表导出与日历订阅。

## Impact

- **服务端**：`models/guild.py`、`api/v1/servers.py`、`api/v1/oncall_feed.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
