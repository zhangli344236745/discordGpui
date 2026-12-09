# Proposal

## Why

语音统计只能看全服务器汇总，管理员发现某个频道或成员异常后无法继续下钻；需要按频道与成员筛选同一时间范围的数据。

## What Changes

- `GET /servers/{id}/voice/analytics` 新增可选查询参数：
  - `channel_id`：只看指定语音频道；
  - `user_id`：只看指定成员；
  - 两者可组合，均为 additive。
- 筛选后总计、每日趋势、频道排行、Top 用户与峰值均基于筛选结果。
- 设置页语音卡片支持点击频道行 / 用户行下钻，并显示当前筛选 Chip，点击可清除。
- 补充接口筛选测试与 i18n 文案。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音统计支持按频道/成员筛选钻取。

## Impact

- **服务端**：`api/v1/voice.py`、pytest。
- **客户端**：`net/api.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
