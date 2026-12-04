# Proposal

## Why

开发者无法知道应用被多少服务器安装、实际发送了多少消息、哪些服务器在用，无法评估应用价值或定位低活跃安装。

## What Changes

- 新增 `GET /apps/{app_id}/analytics?days=7|30`，仅应用所有者可访问。
- 返回总安装、活跃安装、新增安装、消息总数、活跃服务器数。
- 返回按天消息与新增安装序列，以及安装服务器使用排行。
- 安装数以服务器维度去重；轮换令牌不会重复计入安装。
- 客户端开发者页新增「分析」入口与 7/30 天切换。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：应用安装与使用分析。

## Impact

- **服务端**：`api/v1/bots.py`、pytest；无数据库结构变更。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/settings/pages.rs`。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
