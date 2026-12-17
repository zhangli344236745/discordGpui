# Proposal

## Why

服务器活动可以绑定频道，但客户端同步活动时丢弃了 `channel_id`，活动卡片只能展示频道名，进行中的活动无法一键进入绑定的语音/Stage 频道。

## What Changes

- 客户端活动模型保留服务端返回的 `channel_id`（旧快照缺省为空）；本地演示活动仍按频道名匹配。
- 新增活动频道目标解析：按 `channel_id` 或频道名定位当前服务器内的绑定频道及其类型。
- 进行中且绑定语音/Stage 频道的活动卡片新增「加入活动频道」按钮：切换到对应服务器与频道，已连接语音时加入房间（幂等），Stage 频道随后加入听众并刷新 Stage 状态。
- 非进行中、频道为文字/论坛或无法定位时给出活动提示且不执行加入。
- 更新 OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：日程活动频道联动与一键加入进行中活动的语音/Stage 频道。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/models.rs`、`net/hydrate.rs`、`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
