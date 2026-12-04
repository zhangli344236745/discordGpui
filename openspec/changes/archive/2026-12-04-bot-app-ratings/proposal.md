# Proposal

## Why

应用目录只有安装与描述，用户无法反馈质量，开发者也没有口碑信号，应用生态缺少最基本的评价闭环。

## What Changes

- 新增应用评分：1–5 星，可选文字评价。
- 每个用户对每个应用只能有一条评分，可更新或删除。
- 只有安装了应用且仍在安装服务器的用户可评分。
- 应用目录与应用列表返回平均分与评价数。
- 新增评价列表接口，返回汇总、分布、我的评分与最近评价。
- 客户端应用目录展示平均分，并提供一键星级评分。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-bots`：应用评分与评价。

## Impact

- **服务端**：`models/integration.py`、`api/v1/bots.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`ui/settings/pages.rs`。
- **验证**：pytest、ruff、迁移升降级、cargo test、build-voice、client-e2e、`openspec validate --all --strict`。
