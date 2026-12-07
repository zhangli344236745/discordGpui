# Proposal

## Why

多服务器运营时重复配置角色与频道覆盖，容易遗漏权限；需要可复用的权限模板。

## What Changes

- 新增权限模板导出：角色、权限矩阵、频道覆盖。
- 新增导入：同名角色合并，缺失角色创建，按频道名映射覆盖。
- 导入写入权限差异审计并广播权限更新。
- 客户端权限页新增导出/从剪贴板导入。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-administration`：跨服务器权限模板。

## Impact

- **服务端**：`api/v1/members.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
