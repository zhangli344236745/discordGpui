# Spec Delta

## ADDED Requirements

### Requirement: 保留策略管理

服务器设置 SHALL 允许有 `MANAGE_SERVER` 的成员查看与保存消息/附件/审计日志保留天数。

#### Scenario: 保存策略

- **WHEN** 管理员把消息保留改为 30 天并保存
- **THEN** 服务端返回新策略，清理任务按新值执行

#### Scenario: 关闭自动清理

- **WHEN** 某类天数设为 0
- **THEN** 该类内容不自动清理

#### Scenario: 无权限

- **WHEN** 普通成员进入页面
- **THEN** 显示加载失败/无权限提示

### Requirement: 法务持有管理

服务器设置 SHALL 展示法务持有列表，并支持为消息/频道/用户新增与解除持有。

#### Scenario: 新增持有

- **WHEN** 管理员选择「消息」、填写目标 id 与备注并添加
- **THEN** 列表出现该持有，清理任务跳过对应内容

#### Scenario: 解除持有

- **WHEN** 管理员点击某条持有的「解除」
- **THEN** 记录删除，后续清理可正常处理

#### Scenario: 重复添加

- **WHEN** 同一目标再次添加持有
- **THEN** 服务端合并为一条并更新备注，不产生重复行
