# Proposal

## Why

日程面板只能逐条删除或导出单个活动的出席明细；管理员或活动较多时需要反复操作，缺少批量选择、批量导出与批量删除能力。

## What Changes

- 日程面板新增「批量管理」模式：卡片显示勾选框，支持逐条勾选、全选当前筛选列表与清空选择。
- 新增批量导出 CSV：勾选时导出所选活动，未勾选时导出当前筛选下的可见活动；包含标题、描述、分类、频道、发起人、状态、时间、时长、报名与签到人数。
- 新增批量删除：工具条两步确认后删除所选活动；在线逐个调用 `DELETE /events/{id}`，本地演示活动直接移除；部分成功时刷新列表并汇总提示，403 映射为发起人/管理员权限提示。
- 关闭日程、退出批量模式、切换服务器或重置会话时清理批量状态；单条删除同步移出选择集。
- 更新 OpenSpec 与 roadmap，并补充 CSV 导出纯函数测试。

## Capabilities

（无新增）

### Modified Capabilities

- `guild-growth`：活动批量选择、CSV 导出与批量删除。

## Impact

- **服务端**：无接口变更（复用既有删除与活动列表接口）。
- **客户端**：`app.rs`、`ui/events_panel.rs`、`i18n.rs`。
- **文档**：`docs/roadmap.md`。
- **验证**：`cargo test`、`cargo check`、`check-warnings.sh`、`build-voice.sh`、`client-e2e.sh`、`pytest`、`ruff`、`openspec validate --all --strict`。
