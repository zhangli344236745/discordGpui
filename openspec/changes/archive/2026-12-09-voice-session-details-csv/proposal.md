# Proposal

## Why

会话明细分页只能在线查看，管理员需要把筛选后的完整会话记录带到表格、审计或外部系统；现有 CSV 只包含汇总。

## What Changes

- 语音统计卡片新增「导出明细 CSV」：
  - 按当前时间范围与频道/成员筛选；
  - 自动分页拉取全部会话（每页 50 条）；
  - 导出用户、频道、加入/离开时间与时长。
- 导出中防重复点击；成功后显示路径，失败显示错误；无数据提示。
- CSV 字段按通用规则转义。
- 抽出明细 CSV 纯函数并加单元测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音会话明细支持全量 CSV 导出。

## Impact

- **客户端**：`net/dto.rs`、`app.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无接口变更，复用分页接口。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
