# Proposal

## Why

Stage 的申请发言目前没有独立权限位，管理员无法禁止某角色申请上麦；同时界面只允许主持人处理已提交的申请，不能主动邀请听众发言、降级发言者或拒绝申请，与 Discord 的 Stage 主持管理仍有差距。

## What Changes

- 权限矩阵新增 `REQUEST_TO_SPEAK`（共 18 项），加入 `@everyone` 基线以保持默认可用，同时允许角色/频道覆盖拒绝。
- `POST /stages/{id}/request` 校验 `REQUEST_TO_SPEAK`（已在发言席位时保持幂等返回 204）。
- Stage 发言席位调整权限放宽为「Stage 发起人（主持人）或 `MANAGE_CHANNELS`」；支持将听众/申请人转为发言者或听众。
- 客户端 Stage 页面增强：
  - 主持人可直接「邀请发言」听众；
  - 发言人可被主持人「降为听众」；
  - 上麦申请可「允许发言」或「拒绝」；
  - 请求/调整失败时展示错误提示并刷新状态。
- 更新权限矩阵客户端 18 项、角色模板与种子、文档与测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：Stage 申请发言权限、主持邀请/降级/拒绝。
- `guild-administration`：权限矩阵扩展为 18 项。

## Impact

- **服务端**：`services/permissions.py`、`api/v1/stage.py`、pytest。
- **客户端**：`data/models.rs`、`data/seed.rs`、`app.rs`、`ui/stage.rs`、`i18n.rs`。
- **文档**：`docs/backend-api.md`、`docs/roadmap.md`。
- **验证**：`pytest`、`ruff`、`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`openspec validate --all --strict`。
