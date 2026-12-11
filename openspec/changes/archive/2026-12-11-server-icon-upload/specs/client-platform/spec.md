# Spec Delta

## ADDED Requirements

### Requirement: 服务器图标展示与上传

客户端 SHALL 展示上传的服务器图标并允许管理员更换。

#### Scenario: 服务器栏

- **WHEN** 服务器有图标
- **THEN** 服务器栏渲染图片，加载中显示徽标占位

#### Scenario: 设置预览

- **WHEN** 打开服务器概览
- **THEN** 预览当前图标或徽标

#### Scenario: 上传

- **WHEN** 管理员选择图片
- **THEN** 上传并设置图标

#### Scenario: 移除

- **WHEN** 管理员点击移除
- **THEN** 恢复首字符徽标

#### Scenario: 离线

- **WHEN** 客户端离线
- **THEN** 提示无法上传图标
