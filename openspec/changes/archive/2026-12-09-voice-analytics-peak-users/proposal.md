# Proposal

## Why

现有语音统计只有总时长与频道排行，管理员看不出同时在线的峰值规模，也不知道哪些成员贡献了最多语音时长；容量规划与运营激励缺少依据。

## What Changes

- 统计接口新增：
  - `totals.peak_concurrency`：时间范围内同时在线语音人数的峰值；
  - `top_users`：按语音时长排序的 Top 5 用户（用户 ID、显示名、会话数、时长）。
- 峰值通过会话起止事件扫描计算，同一时刻先处理离开再处理加入，避免重复计入。
- 客户端 DTO、设置页语音卡片同步展示峰值并发与 Top 用户。
- CSV 导出增加峰值列与用户行。
- 补充接口与算法测试。

## Capabilities

（无新增）

### Modified Capabilities

- `commercial-voice`：语音使用统计增加峰值并发与 Top 用户。

## Impact

- **服务端**：`api/v1/voice.py`、pytest。
- **客户端**：`net/dto.rs`、`ui/server_settings/pages.rs`、`i18n.rs`。
- **接口**：additive，仅新增字段。
- **验证**：`pytest`、`cargo test`、`cargo check`、`openspec validate --all --strict`。
