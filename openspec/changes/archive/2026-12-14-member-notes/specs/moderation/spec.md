# Spec Delta

## ADDED Requirements

### Requirement: 成员审核备注

服务端 SHALL 为管理员提供成员私有审核备注。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 的成员读取或提交备注
- **THEN** 返回 403

#### Scenario: 添加

- **WHEN** 有权限者对存在成员提交 1–500 字正文
- **THEN** 保存并返回作者、时间与正文

#### Scenario: 空正文

- **WHEN** 正文仅空白
- **THEN** 返回 400

#### Scenario: 超长

- **WHEN** 正文超过 500 字
- **THEN** 返回 422

#### Scenario: 目标

- **WHEN** 目标不是服务器成员
- **THEN** 返回 404

#### Scenario: 删除

- **WHEN** 作者或 `MANAGE_SERVER` 删除备注
- **THEN** 记录删除，其它角色删除返回 403

#### Scenario: 审计

- **WHEN** 添加或删除备注
- **THEN** 写入成员类审计日志
