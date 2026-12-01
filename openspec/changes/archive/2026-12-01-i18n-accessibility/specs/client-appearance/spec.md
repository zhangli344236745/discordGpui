# Spec Delta

## ADDED Requirements

### Requirement: 界面语言偏好

客户端 SHALL 支持简体中文与英文选择并持久化；登录页与设置导航 MUST 按所选语言展示，未知语言回退中文。

#### Scenario: 切换英文

- **WHEN** 用户在设置 → 语言选择 English (US)
- **THEN** 登录页与设置侧栏/标题立即使用英文

#### Scenario: 重启恢复

- **WHEN** 客户端重启
- **THEN** 从偏好文件恢复上次语言

#### Scenario: 未知语言

- **WHEN** 偏好文件包含未知语言键
- **THEN** 回退简体中文

#### Scenario: 部分覆盖

- **WHEN** 英文模式打开仍为中文的设置内容
- **THEN** 语言页明确说明英文翻译仍在滚动覆盖
