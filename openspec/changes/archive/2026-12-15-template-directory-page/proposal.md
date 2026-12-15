# Proposal

## Why

热门模板只出现在新建弹层；探索页没有模板入口，用户无法浏览和搜索社区分享的完整模板集合。

## What Changes

- 探索页新增「服务器 / 模板」模式切换。
- 模板模式拉取最多 50 个公开模板，按名称/说明本地筛选。
- 模板卡片展示名称、说明、使用次数、分类/频道数与分享码。
- 「用模板创建」直接打开新建弹层、填入模板码并触发结构预览。
- 空状态、加载状态与中英文文案补齐。

## Capabilities

（无新增）

### Modified Capabilities

- `client-server-content`：探索页模板目录。

## Impact

- **客户端**：`app.rs`、`ui/discover.rs`、`i18n.rs`。
- **服务端**：无变更（复用 `GET /templates?limit=50`）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
