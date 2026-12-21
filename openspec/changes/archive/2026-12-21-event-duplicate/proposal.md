# Proposal

## Why

相似活动需要重复填写标题、描述、分类、频道、开始时间与时长；活动卡片缺少「复制为副本」草稿能力。

## What Changes

- 活动卡片新增「副本」操作：把活动的标题（追加副本后缀）、描述、分类、落地频道、开始偏移与时长预填到创建表单（非编辑态），由用户调整后再创建。
- 已结束活动副本默认开始时间回退为 60 分钟后；其余保持原相对开始时间且不早于 15 分钟后；时长限制在 15–480 分钟。
- 新增副本标题纯函数测试；更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动卡片复制为新活动草稿。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
