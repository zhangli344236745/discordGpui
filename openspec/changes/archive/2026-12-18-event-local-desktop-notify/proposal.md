# Proposal

## Why

离线/演示模式的活动提醒与「活动已开始」虽然会聚合进收件箱，但不会像消息那样触发桌面系统通知与提示音，也不会在系统通知点击时跳转活动频道。

## What Changes

- 新增本地活动通知派发：离线/演示模式下当已报名活动进入提醒窗口或变为进行中时，除聚合进收件箱外，按通知键去重后触发一次提示音（受通知音开关）与桌面系统通知（受系统通知/总通知开关与免打扰）。
- 免打扰期间不派发也不标记已通知，免打扰结束后可补发。
- 桌面通知携带 `event:{event_id}` 深链；点击跳转支持解析事件深链，定位活动并打开绑定频道/日程，进行中且绑定语音/Stage 时直接加入活动频道。
- 重置会话/清除演示数据时清理已通知集合与去重状态。
- 更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：本地活动提醒系统通知、提示音与事件深链点击跳转。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
