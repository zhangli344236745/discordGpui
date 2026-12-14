# Spec Delta

## ADDED Requirements

### Requirement: 服务器文件夹排序

用户 SHALL 能整体调整服务器文件夹顺序。

#### Scenario: 提交完整顺序

- **WHEN** 提交包含全部文件夹 ID 的顺序
- **THEN** position 按顺序重写并返回新列表

#### Scenario: 缺项

- **WHEN** 提交顺序缺少任一文件夹
- **THEN** 返回 400

#### Scenario: 重复或无效

- **WHEN** 顺序包含重复或他人文件夹 ID
- **THEN** 返回 400

#### Scenario: 成员顺序

- **WHEN** 以新顺序提交 server_ids
- **THEN** 重新读取保持该顺序
