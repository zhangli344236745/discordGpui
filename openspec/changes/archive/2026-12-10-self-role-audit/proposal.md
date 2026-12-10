# Proposal

## Why

成员领取/取消自我角色没有审计记录，管理员无法追溯角色变化来源。

## What Changes

- 自我角色领取成功时写入审计日志；
- 取消领取成功时写入审计日志；
- 审计条目包含角色名；
- 补充接口测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：自我角色变更审计。

## Impact

- **服务端**：`api/v1/servers.py`、pytest。
- **客户端**：无变更，复用审计页。
- **验证**：`pytest`、`ruff`、`cargo test`、`client-e2e.sh`、`openspec validate --all --strict`。
