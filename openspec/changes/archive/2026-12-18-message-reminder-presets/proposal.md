# Proposal

## Why

消息提醒浮层只提供 10 分钟、1 小时、明天三档且无自定义入口，无法满足更短（5 分钟、2 小时）或更长（3 天）提醒需求，尽管服务端支持 1 分钟–7 天。

## What Changes

- 消息提醒预设扩展为 5 分钟 / 10 分钟 / 1 小时 / 2 小时 / 明天（24 小时）/ 3 天（4320 分钟），按三列换行布局。
- 新增自定义提醒分钟数输入（1–10080）与「创建」按钮；非法输入显示提示且不发送请求，成功清空输入。
- 补充对应中英文文案；后端补充 7 天边界接受与超界拒绝测试。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：消息提醒预设扩展与自定义分钟数输入。

## Impact

- **服务端**：无接口变更（仅补充边界测试）。
- **客户端**：`app.rs`、`ui/chat/reminder_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
