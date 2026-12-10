# Spec Delta

## ADDED Requirements

### Requirement: 欢迎语预览

客户端 SHALL 在编辑欢迎语模板时显示最终文案预览。

#### Scenario: 占位替换

- **WHEN** 模板包含 `{user}` 或 `{server}`
- **THEN** 预览替换为「你」与当前服务器名

#### Scenario: 空模板

- **WHEN** 模板为空
- **THEN** 预览显示默认欢迎语

#### Scenario: 即时刷新

- **WHEN** 输入发生变化
- **THEN** 预览立即更新

#### Scenario: 英文界面

- **WHEN** 语言为英文且模板为空
- **THEN** 预览显示英文默认文案
