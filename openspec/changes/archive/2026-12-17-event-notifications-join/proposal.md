# Proposal

## Why

服务端已为活动提醒/开始投递 `event` 类型通知，但客户端点击这类通知只跳转频道，不会定位活动或加入绑定的语音/Stage 频道；本地演示/离线模式下的已报名活动也完全没有提醒进入收件箱。

## What Changes

- 新增本地事件通知目标 `NotificationTarget::Event { server, channel, event_id }`，为通知键、服务器筛选与频道静音提供独立语义。
- 离线/演示聚合通知为已报名活动生成确定性本地提醒：活动处于提醒窗口内生成「活动提醒」，进行中生成「活动已开始」。
- 点击活动通知（服务端 `kind=event` 的频道目标或本地事件目标）：
  - 打开绑定频道并刷新会话，展开日程面板并选中对应活动；
  - 若活动进行中且绑定语音/Stage 频道，复用活动频道加入逻辑直接进入语音房间/Stage 听众；
  - 非进行中活动只打开频道并显示提示。
- 服务端事件提醒测试补充校验通知目标为绑定频道，客户端补充本地通知生成与目标匹配测试。
- 更新 OpenSpec、backend-api 说明与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：活动提醒本地生成、事件通知目标与点击直达活动频道。

## Impact

- **服务端**：无接口行为变更（仅补充测试断言）。
- **客户端**：`data/models.rs`、`app.rs`、`ui/chat/inbox_panel.rs`、`i18n.rs`（如有新文案）。
- **文档**：`docs/roadmap.md`、`docs/backend-api.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
