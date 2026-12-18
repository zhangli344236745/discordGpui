# Proposal

## Why

到期提醒通知目前只指向频道/私信/群组，点击后无法定位到被提醒的原消息；消息提醒浮层创建的提醒到点后仍需手动翻找。

## What Changes

- 服务端投递到期提醒通知时使用 `target_kind=reminder` 与 `target_id={kind}:{scope_id}:{message_id}`；目标 ID 长度不超过既有列宽。
- 客户端同步通知与实时通知均解析 `reminder` 目标为原频道/私信/群组目标并保留原消息 ID；旧通知目标保持兼容。
- 点击带原消息 ID 的通知时，在打开目标会话后定位并高亮原消息；未加载时设置待定位并继续向上加载，直到找到或没有更早消息。
- 更新通知模型、所有构造点、服务端测试、OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `search-and-notifications`：消息提醒通知点击直达并定位原消息。

## Impact

- **服务端**：`services/reminders.py` 提醒通知目标改为 `reminder` 编码格式（仅新通知；仍通过 notifications 表/推送下发）。
- **客户端**：`data/models.rs`、`net/hydrate.rs`、`app.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
