# Proposal

## Why

设置页结构已英文化，但动态状态（音频处理、麦克风测试、服务状态、SLA、运营加载、版本）与自定义按钮/说明仍会回退中文。

## What Changes

- 翻译设置页动态状态：
  - 音频处理当前模式与硬件优先提示；
  - 麦克风测试录音/完成状态、按钮与回放；
  - 摄像头预览空状态与平台限制；
  - 设备缺省提示。
- 翻译支持与状态页：
  - 更新检查；
  - 服务整体与组件状态；
  - SLA 采样、每日可用率、检查/降级次数、事件持续分钟；
  - 版本号。
- 翻译开发者/运营页加载状态与时间范围（近 7 天/近 30 天/近 N 天）。
- 补充字典测试。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：设置页动态状态英文化（第三批）。

## Impact

- **客户端**：`src/i18n.rs`、`src/ui/settings/pages.rs`、`src/voice/mod.rs`。
- **服务端**：无改动。
- **验证**：`cargo test`、`scripts/build-voice.sh`、`scripts/client-e2e.sh`（英文设置页）、`scripts/voice-e2e.sh`、`pytest`、`openspec validate --all --strict`。
