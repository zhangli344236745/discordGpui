# Proposal

## Why

服务端允许 0–1440 分钟任意活动提醒，客户端也提供 5/15/60/120 分钟预设，但当服务端返回其他提醒值（例如 30 分钟）时卡片没有任何选中状态，用户也无法在客户端微调自定义提醒时间。

## What Changes

- 活动卡片为已报名且未开始的活动新增提醒微调按钮「−5」「+5」：在 0–1440 分钟范围内按 5 分钟步进调整，并复用现有在线 RSVP / 离线本地保存逻辑。
- 当当前提醒分钟数不在 5/15/60/120/0 预设中时，卡片显示自定义提醒选中项「提前 N 分钟」（英文界面为 `N min before`）。
- 新增提醒钳制纯函数与测试；补充英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动提醒预设外自定义分钟数展示与 ±5 分钟微调。

## Impact

- **服务端**：无接口变更（复用 `PUT /events/{id}/rsvp` 的 0–1440 校验）。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
