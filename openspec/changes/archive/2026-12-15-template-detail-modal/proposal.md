# Proposal

## Why

探索页模板卡片只有「用模板创建」；用户想先看清分类/频道结构再决定，却没有详情入口。

## What Changes

- 模板卡片新增「查看结构」。
- 详情弹层展示名称、分享码、使用次数、说明、分类与频道结构。
- 详情加载中/失败状态明确提示。
- 详情内「用模板创建」关闭弹层并打开预填模板码的新建弹层。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：模板目录详情弹层。

## Impact

- **客户端**：`app.rs`、`ui/discover.rs`、`i18n.rs`。
- **服务端**：无变更（复用公开模板摘要 `preview`）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
