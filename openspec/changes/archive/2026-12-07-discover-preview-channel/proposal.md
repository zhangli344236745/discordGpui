# Proposal

## Why

详情预览能看频道与规则，但看不到实际聊天氛围与成员构成，用户仍难以判断是否加入。

## What Changes

- 服务器新增可选「试读频道」。
- 发现页详情返回试读频道最近 10 条消息、前 8 名成员预览。
- 所有者可在概览选择/关闭试读频道。
- 客户端详情展示成员预览与试读消息。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `guild-growth`：试读频道与成员预览。

## Impact

- **服务端**：`models/guild.py`、`schemas/guild.py`、`api/v1/servers.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`data/models.rs`、`app.rs`、`ui/discover.rs`、`ui/server_settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
