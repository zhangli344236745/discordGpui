# Proposal

## Why

按键说话松开按键会立刻闭麦，语速快或尾音较轻时容易被截断；用户需要可选的松手延迟时间来平滑收尾。

## What Changes

- 新增偏好 `push_to_talk_release_ms`（可选 0 / 200 / 500 / 1000 ms，默认 0；旧配置兼容，非法值吸附到最近档位）。
- 按键说话松开时：延迟为 0 立即闭麦；否则等待延迟后闭麦，期间重新按住按键会取消旧的延迟闭麦任务。
- 设置页「语音输入」新增「松手延迟」循环切换行与说明；重置设置恢复 0 ms。
- 切换按键、关闭按键说话或离开语音时取消待执行的延迟闭麦并确保麦克风关闭。
- 更新 OpenSpec 与 roadmap，并补充纯函数与偏好往返测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：按键说话松手延迟配置与延迟闭麦调度。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
