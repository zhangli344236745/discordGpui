# Proposal

## Why

Discord 语音频道支持人数上限（0–99，0 表示不限），目前我们的语音/Stage 频道没有容量控制，管理员无法限制小房间或活动房间人数，也无法阻止超额加入。

## What Changes

- `channels` 新增 `user_limit` 整数（0–99，默认 0=不限）及迁移。
- 频道树/详情 `ChannelOut` 与创建/更新接口支持 `user_limit`；非语音/Stage 频道设置人数上限返回 400。
- `POST /channels/{id}/voice/join` 在 `user_limit > 0` 时校验当前房间参与者数，已满返回 409；已在房间内成员刷新加入不重复计数。
- 客户端频道模型/DTO 同步 `user_limit`：
  - 语音频道行显示人数上限提示；
  - 频道菜单提供「设置人数上限」弹层（0–99，取消/保存，非法输入提示）；
  - 保存后乐观更新本地频道并调用服务端，失败回滚提示。
- 更新文档、OpenSpec、roadmap 与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音频道人数上限配置与加入校验。
- `client-server-content`：语音频道人数上限展示与编辑。

## Impact

- **服务端**：`models/channel.py`、`schemas/message.py`、`api/v1/channels.py`、`api/v1/voice.py`、迁移、pytest。
- **客户端**：`data/models.rs`、`net/dto.rs`、`net/hydrate.rs`、`net/api.rs`、`app.rs`、`ui/channel_sidebar.rs`、`ui/channel_menu.rs`、新增 `ui/voice_limit_dialog.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、迁移升降级、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
