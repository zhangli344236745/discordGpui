# Proposal

## Why

英文界面下日程面板仍有未翻译文案：表单步进标签（开始时间/持续时间）、报名按钮与报名人数/已报名/发起的拼接摘要直接显示中文。

## What Changes

- 日程表单步进标签与报名/取消报名按钮接入 `i18n::t`。
- 报名摘要抽出双语纯函数 `event_attendance_summary(count, attending, hosted, english)`，英文显示 `N attending · You're going · Hosted by you`，中文保持原格式。
- 补充英文文案映射与纯函数测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：日程面板英文界面动态文案。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
