# Spec Delta

## ADDED Requirements

### Requirement: 服务器横幅展示

客户端 SHALL 展示并管理服务器横幅。

#### Scenario: 概览预览

- **WHEN** 打开服务器概览
- **THEN** 显示横幅或占位

#### Scenario: 上传

- **WHEN** 管理员选择图片
- **THEN** 上传并刷新预览

#### Scenario: 移除

- **WHEN** 管理员点击移除
- **THEN** 恢复占位

#### Scenario: 发现页

- **WHEN** 服务器详情有横幅
- **THEN** 顶部显示横幅
