# Proposal

## Why

按键说话按键目前只能固定在 V/B/N/T 四个选项中循环，无法使用用户习惯的其他字母或数字键。

## What Changes

- 按键说话按键支持任意单个字母或数字（大小写归一化，非法值回退 V），偏好 `push_to_talk_key` 兼容旧值。
- 设置页点击「按键说话按键」切换进入按键录制监听：状态显示「请按下新按键…（Esc 取消）」，按下任意字母/数字键即保存，Esc 或再次点击取消。
- 监听期间吞掉其他快捷键，避免误触发；进入监听、切换按键或关闭设置时释放未结束的按键说话状态。
- 更新 OpenSpec 与 roadmap，并补充按键归一化/循环纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：按键说话按键监听录制与任意字母/数字键支持。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
