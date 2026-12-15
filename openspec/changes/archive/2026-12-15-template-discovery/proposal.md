# Proposal

## Why

模板只能靠分享码传播；新用户不知道有哪些可用模板，也无法从热门模板快速开始。

## What Changes

- 新增 `GET /templates` 公开目录：支持 `q` 搜索、`limit`，按使用次数与创建时间排序。
- 新建服务器弹层在打开时拉取最多 6 个热门模板，以芯片展示名称与使用次数。
- 点击热门模板自动填入模板码并触发结构预览。
- 目录接口补充排序、搜索与 limit 测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：公开模板目录。
- `client-server-content`：新建弹层热门模板入口。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/create_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
