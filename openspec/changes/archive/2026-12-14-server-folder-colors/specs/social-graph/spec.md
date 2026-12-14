# Spec Delta

## ADDED Requirements

### Requirement: 服务器文件夹颜色

服务端 SHALL 为每个文件夹保存颜色。

#### Scenario: 默认

- **WHEN** 新建文件夹未提交颜色
- **THEN** 颜色为 #5865F2

#### Scenario: 指定颜色

- **WHEN** 新建或修改提交 0–0xFFFFFF
- **THEN** 保存并返回该颜色

#### Scenario: 非法颜色

- **WHEN** 提交负值或超过 0xFFFFFF
- **THEN** 返回 422

#### Scenario: 读取

- **WHEN** 列出文件夹
- **THEN** 返回颜色
