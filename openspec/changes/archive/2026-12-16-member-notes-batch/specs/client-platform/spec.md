# Spec Delta

## ADDED Requirements

### Requirement: 成员页导出审核备注

客户端 SHALL 在成员页提供批量导出审核备注。

#### Scenario: 导出

- **WHEN** 点击「导出审核备注」
- **THEN** 拉取全部备注并以 CSV 写入剪贴板

#### Scenario: 提示

- **WHEN** 导出成功
- **THEN** 显示已复制的备注条数

#### Scenario: 失败

- **WHEN** 离线、无权限或请求失败
- **THEN** 显示对应提示
