# Spec Delta

## ADDED Requirements

### Requirement: 设置页英文化

客户端 SHALL 在 English 下翻译设置页主要结构与常用选项。

#### Scenario: 页面标题

- **WHEN** 打开声音、通知、外观等设置页
- **THEN** 标题与说明使用英文

#### Scenario: 开关与说明

- **WHEN** 显示设置开关
- **THEN** 标题与描述使用英文

#### Scenario: 设备与音量

- **WHEN** 显示输入/输出设备、音量、帧率等行
- **THEN** 标签与按钮使用英文

#### Scenario: 分组标题

- **WHEN** 显示设置分组
- **THEN** 分组标题使用英文

#### Scenario: 未覆盖文案

- **WHEN** 设置页字符串未收录
- **THEN** 回退中文，不影响功能

#### Scenario: 英文渲染

- **WHEN** 以 en-US 且直接打开设置页启动
- **THEN** 页面正常渲染，不崩溃
