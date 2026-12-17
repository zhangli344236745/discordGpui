# Proposal

## Why

按键说话目前固定为 V 键，设置页说明也写死按住 V；用户无法避开常用键或按习惯更换按键。

## What Changes

- 新增偏好 `push_to_talk_key`（默认 `v`，合法值 V/B/N/T），旧偏好缺省兼容并持久化。
- 设置页「语音输入」新增「按键说话按键」循环切换行与可选按键提示；按键说话开关说明更新为按住所选按键。
- 全局按键入口与松开事件按当前配置键工作，大小写归一化；切换按键时释放未结束的按键说话状态。
- 重置设置恢复 V 键；补充纯函数与偏好往返测试，更新 OpenSpec 与 roadmap。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：按键说话按键可配置、持久化并按配置响应。

## Impact

- **服务端**：无接口变更。
- **客户端**：`data/persist.rs`、`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
