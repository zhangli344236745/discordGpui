# Spec Delta

## ADDED Requirements

### Requirement: 设置页动态状态英文化

客户端 SHALL 在 English 下翻译设置页动态状态与自定义说明。

#### Scenario: 音频处理状态

- **WHEN** 已连接语音并显示音频处理模式
- **THEN** 显示 Current/Off/Hardware/Software 等英文

#### Scenario: 麦克风测试状态

- **WHEN** 录音中或测试完成
- **THEN** 状态、开始/停止与回放使用英文

#### Scenario: 摄像头提示

- **WHEN** 未加入语音或平台不支持摄像头
- **THEN** 提示使用英文

#### Scenario: 服务状态

- **WHEN** 显示整体状态、组件状态或最近降级
- **THEN** 使用英文状态文案

#### Scenario: SLA

- **WHEN** 显示采样、每日可用率、检查/降级次数或事件分钟
- **THEN** 数字格式不变，文案使用英文

#### Scenario: 运营/开发者

- **WHEN** 显示加载状态或近 7/30/N 天
- **THEN** 使用英文文案
