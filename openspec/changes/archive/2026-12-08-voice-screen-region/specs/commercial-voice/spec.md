# Spec Delta

## ADDED Requirements

### Requirement: 屏幕共享区域选择

系统 SHALL 允许用户在共享画面预览上拖拽选择要发布的区域。

#### Scenario: 打开选择器

- **WHEN** 用户正在共享屏幕并点击「区域」
- **THEN** 显示本端共享画面与区域选择器

#### Scenario: 拖拽选区

- **WHEN** 用户在预览上按住并拖动
- **THEN** 实时显示矩形选区，且最小为画面 2%

#### Scenario: 应用选区

- **WHEN** 用户点击「应用选区」
- **THEN** 以该区域重启采集，仅发布选区画面

#### Scenario: 恢复整屏

- **WHEN** 用户点击「恢复整屏」
- **THEN** 取消裁剪并重新发布完整画面

#### Scenario: 尺寸对齐

- **WHEN** 选区换算为像素
- **THEN** 坐标与宽高均为偶数且不越出画面

#### Scenario: 切换目标

- **WHEN** 用户选择新的共享目标
- **THEN** 清空旧区域并从整屏开始

#### Scenario: 停止共享

- **WHEN** 用户停止或暂停共享
- **THEN** 关闭选择器并清空区域
