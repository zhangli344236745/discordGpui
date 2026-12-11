# Proposal

## Why

欢迎屏幕是新成员进入服务器的第一屏，仍只显示首字符徽标，没有品牌横幅。

## What Changes

- 欢迎屏幕顶部展示服务器横幅。
- 头部徽标改用统一 `server_icon`，支持上传图标。
- 无横幅/无图标时保持原占位。
- 不新增接口。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：欢迎屏幕横幅与图标。

## Impact

- **客户端**：`ui/welcome.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
