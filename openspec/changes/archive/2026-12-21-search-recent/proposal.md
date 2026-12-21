# Proposal

## Why

搜索中心每次打开都为空，用户无法快速复用最近的关键词或高级过滤组合（如 `from:` / `has:`）。

## What Changes

- 新增持久化偏好 `recent_searches`（最多 8 条，去空白、大小写不敏感去重、最新在前）。
- 搜索中心在查询为空时显示「最近搜索」快捷 chips 与「清空」；点击快捷项写入搜索框并立即执行搜索。
- 回车提交搜索或点击某条搜索结果时记录当前搜索词；重置设置/演示重置清空最近搜索。
- 更新 OpenSpec 与 roadmap，并补充纯函数与偏好往返测试。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：搜索中心最近搜索记录与快捷复用。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/search_center.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
