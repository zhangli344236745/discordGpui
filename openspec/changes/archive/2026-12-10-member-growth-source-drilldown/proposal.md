# Proposal

## Why

成员增长来源只能看到总数，管理员无法查看某一来源带来的加入趋势；需要按来源钻取。

## What Changes

- 成员增长接口新增可选 `source` 参数，只看指定来源的加入事件。
- 汇总、每日趋势与来源列表都基于筛选结果。
- 客户端点击来源行按来源筛选，并显示可清除的筛选 Chip。
- 切换服务器或清空筛选时恢复全部来源。
- 补接口与筛选测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：成员增长按来源钻取。
- `client-platform`：成员增长来源筛选。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
