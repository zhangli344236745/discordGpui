# Proposal

## Why

用户设置与服务器设置中大量小标题、字段标签、说明与空状态仍只显示中文；切换 English 后页面中英混排，影响可商用观感。

## What Changes

- 补齐 134 条设置相关英文文案：分组小标题、字段标签、说明、空状态、权限/审核/邀请/语音/运营等。
- `chip_label` 与加成主按钮在控件内部统一翻译。
- 保留 `{args}` / `{user}` / `{server}` 占位符。
- 增加代表性文案断言。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置页小标题/标签/说明英文覆盖。

## Impact

- **客户端**：`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`（English UI）、`openspec validate --all --strict`。
