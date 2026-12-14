# Proposal

## Why

角色与成员操作已有审计目标，但频道/分类操作仍为空，无法按频道追溯或跳转。

## What Changes

- 分类创建/重命名/删除写入分类 ID。
- 频道创建/重命名/主题/慢速模式/删除写入频道 ID。
- 客户端已有目标解析与跳转逻辑自动生效。
- 补充频道创建审计 target 测试。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：频道/分类审计目标。

## Impact

- **服务端**：`api/v1/channels.py`、pytest。
- **客户端**：无变更。
- **验证**：`pytest`、`ruff`、`cargo test`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
