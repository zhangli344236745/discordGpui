# Spec Delta

## ADDED Requirements

### Requirement: 应用权限清单与安装授权

应用 SHALL 声明 scope 与权限；服务器安装应用 MUST 只授予应用声明过的权限子集。

#### Scenario: 声明权限

- **WHEN** 开发者创建应用并选择发送消息与嵌入链接
- **THEN** 应用详情返回对应权限清单

#### Scenario: 非法权限

- **WHEN** 创建或更新应用时提交未知权限
- **THEN** 返回 400

#### Scenario: 安装子集

- **WHEN** 管理员安装应用并只授予部分权限
- **THEN** 安装令牌记录该子集，响应返回实际授予权限

#### Scenario: 越权安装

- **WHEN** 管理员请求应用未声明的权限
- **THEN** 返回 400 且安装不变

#### Scenario: 默认安装

- **WHEN** 旧客户端安装应用且不传权限
- **THEN** 授予应用声明的全部权限

### Requirement: 应用目录搜索与筛选

应用目录 SHALL 支持按关键词、分类与排序筛选。

#### Scenario: 关键词搜索

- **WHEN** 请求 `GET /apps?q=搜索测试`
- **THEN** 只返回名称或描述包含该关键词的应用

#### Scenario: 分类筛选

- **WHEN** 请求 `GET /apps?category=game`
- **THEN** 只返回游戏分类应用

#### Scenario: 热门排序

- **WHEN** 请求 `GET /apps?sort=popular`
- **THEN** 按安装数从高到低返回

#### Scenario: 无结果

- **WHEN** 没有应用匹配关键词
- **THEN** 返回空数组
