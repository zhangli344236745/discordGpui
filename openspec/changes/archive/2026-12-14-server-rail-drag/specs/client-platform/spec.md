# Spec Delta

## ADDED Requirements

### Requirement: 服务器栏拖拽

客户端 SHALL 支持在服务器栏拖拽文件夹与服务器。

#### Scenario: 文件夹排序

- **WHEN** 把文件夹标题拖到另一个文件夹卡片
- **THEN** 文件夹移动到目标位置并同步顺序

#### Scenario: 服务器入组

- **WHEN** 把服务器图标拖到文件夹卡片
- **THEN** 服务器加入该文件夹并从原文件夹移出

#### Scenario: 原地放置

- **WHEN** 拖到当前位置
- **THEN** 不发送请求

#### Scenario: 点击不受影响

- **WHEN** 未发生拖动就点击服务器或文件夹
- **THEN** 保持原有切换/折叠行为

#### Scenario: 同步失败

- **WHEN** 排序或归组请求失败
- **THEN** 回滚本地状态并提示
