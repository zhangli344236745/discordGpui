# Spec Delta

## ADDED Requirements

### Requirement: 邀请弹层横幅

客户端 SHALL 在邀请弹层展示服务器横幅。

#### Scenario: 有横幅

- **WHEN** 服务器已上传横幅
- **THEN** 邀请弹层标题下显示横幅

#### Scenario: 无横幅

- **WHEN** 服务器没有横幅
- **THEN** 不显示横幅且不占位

#### Scenario: 加载中

- **WHEN** 图片尚未缓存
- **THEN** 不显示占位图

#### Scenario: 原弹层

- **WHEN** 其它弹层使用通用 dialog
- **THEN** 布局与行为不变
