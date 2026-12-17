# Proposal

## Why

语音治理动作目前只校验权限位，没有角色层级保护：仅有 `MUTE_MEMBERS`/`DEAFEN_MEMBERS`/`MOVE_MEMBERS` 的低角色版主可以静音、Deafen、移动甚至移出角色高于自己的成员或管理员，与 Discord 的层级规则不一致，存在越权风险。

## What Changes

- `PATCH /voice/{room}/participants/{identity}` 在权限校验后增加角色层级校验：
  - 服务器所有者或操作自己时不受限；
  - 其他情况操作者最高角色位置必须严格高于目标成员最高角色位置，否则返回 403。
- 适用于静音/取消静音、服务器 Deafen、摄像头/共享关闭、移出与移动等全部语音治理动作。
- 客户端沿用现有错误提示与列表刷新逻辑，展示服务端层级拒绝信息。
- 补充服务端测试（低角色不能操作高角色、所有者可操作、操作自己允许）与文档。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音治理动作角色层级校验。

## Impact

- **服务端**：`api/v1/voice.py`、pytest。
- **客户端**：无需结构改动（复用现有错误提示/刷新），仅补充文案（如服务端消息已含）。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
