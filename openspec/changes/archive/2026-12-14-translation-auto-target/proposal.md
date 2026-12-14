# Proposal

## Why

多语言社区里用户经常在中英消息之间切换；固定目标语言需要反复改设置。

## What Changes

- 翻译目标新增 `auto`（自动中↔英）。
- 客户端检测消息是否含中日韩统一表意文字：
  - 含中文 → 翻译为 en；
  - 不含 → 翻译为 zh。
- 服务端同步允许 `auto`。
- 补接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：翻译目标支持自动。
- `client-platform`：自动中英翻译目标。

## Impact

- **服务端**：`api/v1/users.py`、pytest。
- **客户端**：`app.rs`、`ui/settings/pages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
