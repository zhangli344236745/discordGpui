# Proposal

## Why

好友列表只能依赖对方显示名识别；缺少仅自己可见的备注，无法记录「怎么认识的」「一起玩什么」等信息。

## What Changes

- 新增 `friend_notes` 表（user_id、friend_id、note、updated_at）。
- 新增 `GET /friend-notes` 与 `PUT /friend-notes/{user_id}`；只允许对好友设置。
- 留空保存即清除备注；上限 256 字符。
- 资料卡对好友展示备注区，可添加/编辑备注。
- 备注写入本地快照，离线可读；联网启动拉取。
- 新增 `FRIEND_NOTE_UPDATE` 用户级 Gateway 事件，多端即时同步。

## Capabilities

（无新增）

### Modified Capabilities

- `social-graph`：好友备注存储与接口。
- `client-social`：资料卡备注展示与编辑。

## Impact

- **服务端**：`models/social.py`、`models/__init__.py`、`schemas/social.py`、`api/v1/social.py`、`realtime/events.py`、迁移、pytest。
- **客户端**：`net/dto.rs`、`net/api.rs`、`data/persist.rs`、`app.rs`、`ui/profile_card.rs`、`ui/friend_note_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`scripts/check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
