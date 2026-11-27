# Spec Delta

## ADDED Requirements

### Requirement: 自定义表情选择器

表情选择器 SHALL 在插入模式展示当前服务器的自定义表情，点击 MUST 插入 `:name:` 到输入框。

#### Scenario: 已加载图片

- **WHEN** 当前服务器有自定义表情且图片已缓存
- **THEN** 选择器显示「服务器表情」区域与图片，点击插入 `:name:`

#### Scenario: 图片未加载

- **WHEN** 表情存在但图片尚未解码
- **THEN** 显示 `:name:` 文本，点击同样插入

#### Scenario: 回应模式

- **WHEN** 用户对消息添加回应
- **THEN** 不展示服务器表情区域，行为与之前一致
