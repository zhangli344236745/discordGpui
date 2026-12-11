# Spec Delta

## ADDED Requirements

### Requirement: 统一服务器图标

客户端 SHALL 通过统一组件渲染服务器图标。

#### Scenario: 有图标

- **WHEN** 服务器有上传图标
- **THEN** 所有入口显示同一图片

#### Scenario: 加载中

- **WHEN** 图片尚未缓存
- **THEN** 显示首字符徽标占位

#### Scenario: 尺寸

- **WHEN** 不同入口使用不同尺寸
- **THEN** 圆角、裁切与字号按比例统一

#### Scenario: 服务器菜单

- **WHEN** 打开服务器菜单
- **THEN** 头部显示服务器图标
