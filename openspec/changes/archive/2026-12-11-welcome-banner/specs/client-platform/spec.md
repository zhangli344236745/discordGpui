# Spec Delta

## ADDED Requirements

### Requirement: 欢迎屏幕横幅

客户端 SHALL 在服务器欢迎屏幕展示横幅与上传图标。

#### Scenario: 有横幅

- **WHEN** 服务器已上传横幅
- **THEN** 欢迎屏幕顶部显示横幅

#### Scenario: 有图标

- **WHEN** 服务器已上传图标
- **THEN** 头部显示图标

#### Scenario: 无图

- **WHEN** 没有横幅或图标
- **THEN** 保持原占位布局
