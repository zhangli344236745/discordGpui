# Spec Delta

## ADDED Requirements

### Requirement: 审核备注导出

服务端 SHALL 提供成员审核备注 CSV 导出。

#### Scenario: 权限

- **WHEN** 无 `KICK_MEMBERS` 请求导出
- **THEN** 返回 403

#### Scenario: 内容

- **WHEN** 有权限者导出
- **THEN** 返回 `created_at,author,content` 表头与全部备注

#### Scenario: 转义

- **WHEN** 备注包含逗号、引号或换行
- **THEN** 单元格按 CSV 规则转义

#### Scenario: 文件名

- **WHEN** 下载导出
- **THEN** `Content-Disposition` 带目标用户 ID
