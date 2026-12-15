# Spec Delta

## ADDED Requirements

### Requirement: 模板详情弹层

客户端 SHALL 在探索页展示模板结构详情。

#### Scenario: 打开

- **WHEN** 点击模板卡片「查看结构」
- **THEN** 拉取公开摘要并展示分类/频道

#### Scenario: 加载

- **WHEN** 详情请求进行中
- **THEN** 显示加载提示

#### Scenario: 失败

- **WHEN** 结构加载失败
- **THEN** 显示失败提示并保留模板基础信息

#### Scenario: 使用

- **WHEN** 在详情中点击「用模板创建」
- **THEN** 关闭详情并打开预填模板码的新建弹层

#### Scenario: 关闭

- **WHEN** 点击遮罩或关闭按钮
- **THEN** 关闭详情弹层
