# Proposal

## Why

服务器管理页的审核、加成、成员、值班、Webhook 与机器人群组仍散落条件式中文与动态计数；英文界面会混入「无角色」「尚未投递」「N 次加成」等中文。

## What Changes

- 成员筛选与封禁计数。
- 值班当前人员标记、审核规则提示、举报联系人提示。
- 加成进度、等级门槛、剩余次数与人次统计。
- 举报人次数、保留策略天数。
- 机器人与 Webhook 空状态、命令类型与调用计数。
- 权限范围、未知频道、法务持有备注。
- 值班时长格式化英文单位。
- 补充英文词条与回归断言。

## Capabilities

（无新增）

### Modified Capabilities

- `client-platform`：服务器管理页长尾文案英文化。

## Impact

- **客户端**：`src/ui/server_settings/pages.rs`、`i18n.rs`。
- **服务端**：无变更。
- **验证**：`cargo test`、`cargo check`、`client-e2e.sh`、`openspec validate --all --strict`。
