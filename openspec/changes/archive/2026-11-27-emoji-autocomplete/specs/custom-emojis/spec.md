# Spec Delta

## ADDED Requirements

### Requirement: 自定义表情输入补全

客户端 SHALL 在用户输入 `:前缀` 时展示当前服务器的匹配表情，点击后 MUST 插入完整 `:name:`。

#### Scenario: 输入前缀

- **WHEN** 用户输入 `:par` 且服务器有 `party`
- **THEN** 弹出候选列表，点击后插入 `:party: `

#### Scenario: 无匹配

- **WHEN** 前缀没有匹配任何服务器表情
- **THEN** 不显示候选，不影响正常输入

#### Scenario: 已有闭合冒号

- **WHEN** 用户已输入 `:party:`
- **THEN** 不再提示补全

#### Scenario: 图片未加载

- **WHEN** 候选对应图片尚未解码
- **THEN** 显示 `:name:` 文本，点击仍可插入
