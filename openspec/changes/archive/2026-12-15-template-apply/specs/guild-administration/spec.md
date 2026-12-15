# Spec Delta

## ADDED Requirements

### Requirement: 模板应用到已有服务器

服务端 SHALL 把模板结构合并到已有服务器。

#### Scenario: 权限

- **WHEN** 无 `MANAGE_SERVER` 应用模板
- **THEN** 返回 403

#### Scenario: 补缺失

- **WHEN** 模板包含服务器没有的分类/频道
- **THEN** 创建缺失项并返回数量

#### Scenario: 去重

- **WHEN** 同名分类/频道已存在
- **THEN** 跳过并在 `channels_skipped` 中计数

#### Scenario: 重复应用

- **WHEN** 同一模板再次应用
- **THEN** 不创建重复项

#### Scenario: 使用次数

- **WHEN** 应用成功
- **THEN** 模板使用次数 +1

#### Scenario: 结构刷新

- **WHEN** 应用成功
- **THEN** 推送服务器更新事件
