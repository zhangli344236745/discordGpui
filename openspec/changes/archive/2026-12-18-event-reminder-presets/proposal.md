# Proposal

## Why

活动卡片当前只提供提前 15 分钟、1 小时与不提醒三档；用户无法按需选择更临时的 5 分钟提醒或更早的 2 小时提醒，尽管服务端已支持 0–1440 分钟任意提醒值。

## What Changes

- 活动卡片提醒快捷项扩展为：提前 5 分钟 / 15 分钟 / 1 小时 / 2 小时 / 不提醒。
- 补充对应中英文文案；服务端无需修改（已有 0–1440 分钟校验与提醒扫描）。
- 后端补充测试覆盖 2 小时提醒窗口与到期投递。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动个人提醒预设扩展（5 分钟 / 2 小时）。

## Impact

- **服务端**：无接口变更（仅补充测试）。
- **客户端**：`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
