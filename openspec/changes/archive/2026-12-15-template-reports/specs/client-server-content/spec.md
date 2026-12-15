# Spec Delta

## ADDED Requirements

### Requirement: 举报模板

客户端 SHALL 允许从模板详情举报。

#### Scenario: 打开

- **WHEN** 点击「举报模板」
- **THEN** 展示原因选项与补充说明输入

#### Scenario: 提交

- **WHEN** 选择原因并提交
- **THEN** 调用举报接口并显示成功提示

#### Scenario: 失败

- **WHEN** 离线或请求失败
- **THEN** 显示对应提示
