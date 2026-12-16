# Spec Delta

## ADDED Requirements

### Requirement: 全服务器审核备注导出

服务端 SHALL 支持批量查询与导出服务器内全部成员审核备注。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 请求批量接口
- **THEN** 返回 403

#### Scenario: 列表

- **WHEN** 请求全服务器备注
- **THEN** 返回目标成员、作者、时间与正文

#### Scenario: 过滤

- **WHEN** 指定 `author_id` 或 `days`
- **THEN** 只返回匹配记录

#### Scenario: CSV

- **WHEN** 请求 CSV 导出
- **THEN** 返回 `target_id,target_name,created_at,author,content` 并正确转义
