# Proposal

## Why

按键说话按键录制目前只能绑定无修饰键的单个字母或数字；用户常用的 Ctrl/Alt/Shift/Cmd 组合键无法作为按键说话快捷键，且可能与普通快捷键冲突。

## What Changes

- 按键说话绑定改为字符串组合格式（如 `ctrl+shift+v`、`cmd+alt+7`、`x`），兼容旧偏好中的单键值，格式化规范顺序 ctrl/alt/shift/cmd + key，非法值回退 `v`。
- 录制监听读取当前按键与修饰键状态（Control/Alt/Shift/Platform）生成组合绑定；Esc 仍取消。
- 按下检测按完整组合精确匹配（含修饰键）；松开检测只比较主键，允许先松开修饰键再松开主键。
- 设置页标签显示组合（如 `Ctrl + Shift + V`），说明文案更新。
- 更新 OpenSpec 与 roadmap，并补充组合解析/匹配/标签纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：按键说话支持修饰键组合录制与精确匹配。

## Impact

- **服务端**：无接口变更。
- **客户端**：`app.rs`、`ui/settings/pages.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
