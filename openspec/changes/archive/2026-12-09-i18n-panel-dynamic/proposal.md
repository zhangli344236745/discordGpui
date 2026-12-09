# Proposal

## Why

面板、侧栏与通话记录里仍有大量动态中文模板（数量、相对时间、邀请标题等），英文界面会夹杂中文；这些字符串无法用静态 `t()` 直接覆盖。

## What Changes

- 覆盖面板与侧栏动态文案：
  - 消息请求、搜索中心、私信侧栏、邀请弹层；
  - 论坛、好友列表、分类菜单、成员昵称弹层；
  - 服务器菜单、频道侧栏、欢迎页、发现页；
  - 成员列表、通话记录、语音记录、好友分组菜单。
- 统一用 `i18n::is_en()` 分支输出英文模板，中文保持原文。
- 相对时间/时长模板补齐英文单位。
- 增加 i18n 单元断言，防止回归。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：面板与通话动态文案英文化。

## Impact

- **客户端**：`src/ui/*` 多个面板与 `i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
