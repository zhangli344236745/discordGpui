# Proposal

## Why

管理员编辑欢迎语模板时看不到最终效果，容易写错占位符或语气；需要即时预览。

## What Changes

- 模板输入框下方新增预览行。
- 预览用「你」替代 `{user}`，用当前服务器名替代 `{server}`。
- 空模板显示默认欢迎语预览。
- 输入变更即时刷新；回车保存。
- 中英文界面使用对应语言预览。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：欢迎语模板预览。

## Impact

- **客户端**：`app.rs`、`ui/server_settings/pages.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
