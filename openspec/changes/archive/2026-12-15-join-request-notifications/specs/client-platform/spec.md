# Spec Delta

## ADDED Requirements

### Requirement: 加入申请通知

客户端 SHALL 展示并跳转加入申请相关通知。

#### Scenario: 收件箱类型

- **WHEN** 收到 kind=join_request 通知
- **THEN** 显示「加入申请」类型与图标，并归入系统筛选

#### Scenario: 申请跳转

- **WHEN** 点击 target_kind=join_request 的通知
- **THEN** 切换到对应服务器并打开「加入申请」页

#### Scenario: 结果跳转

- **WHEN** 点击 target_kind=server 的通知
- **THEN** 切换到对应服务器

#### Scenario: 缺失服务器

- **WHEN** 目标服务器已不存在
- **THEN** 回退为好友/待处理视图

#### Scenario: 拒绝通知

- **WHEN** 管理员拒绝申请
- **THEN** 申请人收到「加入申请未通过」通知
