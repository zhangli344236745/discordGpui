# Proposal

## Why

私信只加载最近 50 条，没有向上翻页；因此也不能像频道那样做内存裁剪。审计把它列为下一个缺口。

## What Changes

- 客户端私信支持历史分页：
  - 新增 `dm_has_more`（好友 → 是否还有更早）；
  - `has_more_messages()` 在私信视图读取该表；
  - `load_older_messages` 私信分支以最早消息 id 为 `before` 拉取 50 条，去重后前插；
  - 打开私信时记录服务端 `has_more`。
- 启用私信常驻上限：
  - 仅在贴底收到新消息时裁剪到 600 条；
  - 裁剪后 `dm_has_more=true`，可通过「加载更早」重新拉取。
- 服务端补私信分页测试（5 条 / limit=2 逐页取完）。

**BREAKING**：无。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `direct-messaging`：私信历史分页与驻留上限。

## Impact

- **客户端**：`src/app.rs`。
- **后端**：无接口改动（`before`/`has_more` 已存在），仅新增测试。
- **验证**：`pytest`、`ruff`、`cargo test`、client-e2e。
