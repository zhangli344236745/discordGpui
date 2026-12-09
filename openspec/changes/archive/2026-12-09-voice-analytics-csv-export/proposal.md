# Proposal

## Why

服务器语音使用统计目前只能在设置页查看，管理员无法把数据带到表格、汇报或外部告警系统里；缺少可存档的导出能力。

## What Changes

- 服务器设置「增长」页语音使用卡片新增「导出 CSV」。
- 仅在有统计数据时显示导出入口。
- CSV 含表头、总计、每日趋势与频道排行；频道名中的逗号、引号、换行按 CSV 规则转义。
- 导出成功/失败在卡片内显示提示；无数据时提示暂无可导出内容。
- 抽出 `VoiceAnalyticsDto::to_csv()` 纯函数并加单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音使用统计支持 CSV 导出。

## Impact

- **客户端**：`src/net/dto.rs`、`src/app.rs`、`src/ui/server_settings/pages.rs`。
- **服务端**：无接口变更。
- **验证**：`cargo test`、`cargo check`、`openspec validate --all --strict`。
