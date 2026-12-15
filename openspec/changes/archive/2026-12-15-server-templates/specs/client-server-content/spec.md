# Spec Delta

## ADDED Requirements

### Requirement: 模板设置与创建

客户端 SHALL 提供服务端模板的保存与使用入口。

#### Scenario: 保存模板

- **WHEN** 在「服务器模板」页填写名称/说明并保存
- **THEN** 列表出现该模板与分享码

#### Scenario: 复制

- **WHEN** 点击复制模板码
- **THEN** 分享码写入剪贴板

#### Scenario: 删除

- **WHEN** 删除模板
- **THEN** 列表移除且分享码失效

#### Scenario: 用码创建

- **WHEN** 新建服务器时填写模板码
- **THEN** 优先按该模板创建，忽略上方模板卡片

#### Scenario: 未联网

- **WHEN** 离线保存模板或用模板码创建
- **THEN** 提示需要联网且不发起请求
