# Proposal

## Why

搜索中心虽在空态展示了高级过滤语法提示，但需要用户手动输入 `has:` / `pinned:` / `after:` 等 token；常用筛选缺少一键入口。

## What Changes

- 搜索中心空查询时新增「快捷筛选」chips：有图片、有附件、有链接、有回应、已编辑、置顶、今天。
- 点击快捷项把对应 token 追加到搜索框（已存在则不重复、自动去空格）并立即执行搜索。
- 新增 token 追加纯函数与测试、英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：搜索中心快捷过滤 chips。

## Impact

- **服务端**：无接口变更（复用既有搜索操作符）。
- **客户端**：`app.rs`、`ui/search_center.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
