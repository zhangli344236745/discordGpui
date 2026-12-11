# Proposal

## Why

服务器图标上传后，发现页仍只显示首字符徽标；品牌信息在浏览与详情中缺失。

## What Changes

- 发现页列表/推荐/详情 DTO 与模型增加 `icon_url`。
- 三类卡片使用统一图标渲染：有图显示图片，加载中或空值显示徽标。
- 不新增接口，复用服务器列表字段。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：发现页服务器图标。

## Impact

- **客户端**：`net/dto.rs`、`net/hydrate.rs`、`data/models.rs`、`app.rs`、`ui/discover.rs`。
- **服务端**：无变更（`ServerOut` 已含 icon_url）。
- **验证**：`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
