# Spec Delta

## ADDED Requirements

### Requirement: 审核备注归档与恢复

服务端 SHALL 支持将成员审核备注归档或恢复，并按归档状态过滤查询。

#### Scenario: 归档与恢复

- **WHEN** 有权限的管理员对审核备注调用 archive 或 restore
- **THEN** 备注 `archived` 分别变为 true 或 false，返回 ID 与最新状态并写入审计日志

#### Scenario: 重复操作幂等

- **WHEN** 对已归档备注再次归档或对未归档备注再次恢复
- **THEN** 请求成功且状态保持不变

#### Scenario: 权限校验

- **WHEN** 非作者且缺少 `MANAGE_SERVER` 的成员尝试归档/恢复
- **THEN** 返回 403；缺少 `KICK_MEMBERS` 同样返回 403

#### Scenario: 不属于目标的备注

- **WHEN** 备注不存在或不属于指定服务器/目标成员
- **THEN** 返回 404

#### Scenario: 归档筛选

- **WHEN** 列表或导出接口携带 `archived=active|archived|all`
- **THEN** 分别仅返回未归档、仅返回已归档、返回全部备注；省略参数默认仅未归档，非法值返回 422

#### Scenario: 响应包含状态

- **WHEN** 查询成员备注或全服务器备注
- **THEN** 每条记录包含 `archived` 布尔字段

#### Scenario: 清理包含已归档

- **WHEN** 管理员按天数清理旧审核备注
- **THEN** 早于截止时间的备注无论是否归档都会被删除
