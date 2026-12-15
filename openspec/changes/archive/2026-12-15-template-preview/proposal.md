# Proposal

## Why

填写模板码创建服务器前看不到模板内容，用户只能先建服再发现结构不符。

## What Changes

- 公开模板摘要接口返回 `preview`：分类与频道（名称、类型）。
- 新建服务器弹层在模板码旁新增「预览模板」按钮，Enter 也可预览。
- 预览展示模板名称、分享码、使用次数、说明与分类/频道结构。
- 修改模板码自动清空旧预览；无效码与离线给出提示。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-administration`：公开模板摘要包含结构预览。
- `client-server-content`：新建弹层模板码预览。

## Impact

- **服务端**：`schemas/guild.py`、`api/v1/servers.py`、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`data/models.rs`、`app.rs`、`ui/create_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
