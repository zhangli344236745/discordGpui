# Spec Delta

## ADDED Requirements

### Requirement: 清理旧备注弹层

客户端 SHALL 在成员页提供清理旧备注入口。

#### Scenario: 打开

- **WHEN** 点击「清理旧备注」
- **THEN** 打开弹层并默认填入 30

#### Scenario: 提交

- **WHEN** 输入有效天数并点击清理或按 Enter
- **THEN** 调用清理接口并在成员页显示删除数量

#### Scenario: 非法输入

- **WHEN** 输入非数字或超出 1–3650
- **THEN** 提示且不关闭弹层

#### Scenario: 失败

- **WHEN** 无权限、离线或请求失败
- **THEN** 成员页显示对应提示
