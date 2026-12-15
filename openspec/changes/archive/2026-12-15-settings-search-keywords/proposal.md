# Proposal

## Why

用户设置搜索只匹配分类标题；输入「免打扰」「麦克风」「translate」等实际功能词找不到对应页面。

## What Changes

- 为 14 个用户设置分类补充中英文关键词。
- 搜索同时匹配两种语言的标题与关键词，空查询匹配全部。
- 新增纯函数 `settings_section_matches` 与单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置搜索关键词覆盖。

## Impact

- **客户端**：`i18n.rs`、`ui/settings/sidebar.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
