# Proposal

## Why

设置页「数据与存储」可管理快照与浏览位置，但无法查看或清理内存中的图片预览缓存（最多 256 项）；需要清空占用或重试图加载时缺少入口。

## What Changes

- `BoundedCache` 新增 `len()` 与 `clear()`。
- 设置页「数据与存储」新增「图片缓存」分区：显示当前缓存数量/上限 256，并提供「清空图片缓存」按钮。
- 清空时同时清除已缓存渲染图与加载中去重集合，更新「最近一次操作」提示并重绘。
- 补充缓存清空/计数测试、英文文案、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-client-resilience`：图片预览缓存统计与一键清空。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
