# Spec Delta

## ADDED Requirements

### Requirement: 斜杠命令调用统计

系统 SHALL 记录每个自定义斜杠命令的累计调用次数与最近调用时间，并在管理列表中返回；失败或未找到命令 MUST NOT 计数。

#### Scenario: 调用后统计

- **WHEN** 成员成功执行 `/deploy prod`
- **THEN** 该命令 `use_count` +1，`last_used_at` 更新为本次时间

#### Scenario: 管理页展示

- **WHEN** 管理员打开服务器设置 → 斜杠命令
- **THEN** 自定义命令显示「已调用 N 次」与「最近 HH:MM」

#### Scenario: 内置命令

- **WHEN** 命令是纯内置 `/help` 或 `/shrug`
- **THEN** 列表显示「内置命令」，不伪造调用次数

#### Scenario: 未找到或失败

- **WHEN** 请求不存在的命令，或发送失败
- **THEN** 不增加任何统计

#### Scenario: 旧数据库迁移

- **WHEN** 对已有数据库执行 `alembic upgrade head`
- **THEN** 增加两列，旧命令 `use_count=0`、`last_used_at=NULL`
