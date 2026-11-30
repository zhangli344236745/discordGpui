# Proposal

## Why

商业产品需要让用户能反馈问题并了解服务是否正常；当前只有静态帮助文章，没有工单入口，也没有状态页。

## What Changes

- 新增支持工单表与 `POST/GET /support/tickets`：分类、标题、描述、状态与时间，用户只能查看自己的工单。
- 新增公开 `GET /status`：API、数据库、实时网关、语音、附件组件状态与检查时间。
- 用户设置新增「支持与状态」页：服务状态、提交工单、我的工单列表。
- 工单提交成功提示通过账号邮箱联系。

**BREAKING**：无。新表与新接口为 additive。

## Capabilities

### New Capabilities

（无）

### Modified Capabilities

- `commercial-operations`：客户支持工单与服务状态页。

## Impact

- **后端**：`models/misc.py`、`api/v1/support.py`、`system.py`、Alembic `t1e2f3a4b5c6`。
- **客户端**：DTO/API、设置页。
- **验证**：pytest、ruff、cargo test、build-voice、client-e2e。
