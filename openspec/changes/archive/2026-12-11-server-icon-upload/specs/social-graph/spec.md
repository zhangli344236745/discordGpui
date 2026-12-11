# Spec Delta

## ADDED Requirements

### Requirement: 服务器图标上传

服务器 SHALL 支持上传图片作为图标。

#### Scenario: 上传

- **WHEN** 管理员上传图片附件并提交
- **THEN** 服务器 `icon_url` 更新为存储地址

#### Scenario: 权限

- **WHEN** 非管理员提交
- **THEN** 返回 403

#### Scenario: 类型

- **WHEN** 附件不是图片或不属于上传者
- **THEN** 返回 404

#### Scenario: 移除

- **WHEN** 管理员移除图标
- **THEN** `icon_url` 清空并广播服务器更新

#### Scenario: 空值

- **WHEN** 未上传图标
- **THEN** 客户端使用首字符徽标
