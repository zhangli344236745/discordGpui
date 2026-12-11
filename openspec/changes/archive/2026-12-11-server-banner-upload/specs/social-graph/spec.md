# Spec Delta

## ADDED Requirements

### Requirement: 服务器横幅上传

服务器 SHALL 支持上传图片作为横幅。

#### Scenario: 上传

- **WHEN** 管理员上传图片附件
- **THEN** `banner_url` 更新为存储地址

#### Scenario: 类型

- **WHEN** 附件不是图片或不属于上传者
- **THEN** 返回 404

#### Scenario: 移除

- **WHEN** 管理员移除横幅
- **THEN** URL 清空并广播服务器更新

#### Scenario: 空值

- **WHEN** 未上传横幅
- **THEN** 客户端显示占位
