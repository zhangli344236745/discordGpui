# Spec Delta

## ADDED Requirements

### Requirement: 欢迎语模板编辑

客户端 SHALL 允许管理员编辑欢迎语模板。

#### Scenario: 预填

- **WHEN** 打开服务器设置
- **THEN** 模板输入框显示当前模板

#### Scenario: 保存

- **WHEN** 点击保存
- **THEN** 客户端提交模板并显示失败回滚提示

#### Scenario: 占位提示

- **WHEN** 输入框为空
- **THEN** 显示支持 `{user}` 与 `{server}` 的占位提示
