# Spec Delta

## ADDED Requirements

### Requirement: 发现页服务器图标

客户端 SHALL 在发现页展示服务器上传图标。

#### Scenario: 网格卡片

- **WHEN** 服务器有图标
- **THEN** 卡片显示图标

#### Scenario: 推荐行

- **WHEN** 服务器有图标
- **THEN** 推荐行显示图标

#### Scenario: 详情

- **WHEN** 打开服务器详情
- **THEN** 标题区显示图标

#### Scenario: 加载中

- **WHEN** 图片尚未加载
- **THEN** 显示首字符徽标占位

#### Scenario: 无图标

- **WHEN** 服务器未上传图标
- **THEN** 显示徽标
