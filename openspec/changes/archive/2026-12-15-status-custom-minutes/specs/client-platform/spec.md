# Spec Delta

## ADDED Requirements

### Requirement: 自定义状态自定义分钟

客户端 SHALL 支持输入任意 1–10080 分钟的清除时长。

#### Scenario: 应用

- **WHEN** 输入有效分钟并点击「应用自定义」或按 Enter
- **THEN** 选择该时长并随保存提交

#### Scenario: 非法

- **WHEN** 输入为空、0、超过 10080 或非数字
- **THEN** 提示且不改变当前选择

#### Scenario: 高亮

- **WHEN** 当前选择不是预设值
- **THEN** 「应用自定义」高亮

#### Scenario: 清除状态

- **WHEN** 点击「清除状态」
- **THEN** 清空状态文本与过期时间并立即保存
