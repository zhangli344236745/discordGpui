# Spec Delta

## ADDED Requirements

### Requirement: 好友备注

用户 SHALL 能为好友保存仅自己可见的备注。

#### Scenario: 保存

- **WHEN** 对好友提交非空备注
- **THEN** 返回去除首尾空白后的备注并持久化

#### Scenario: 更新

- **WHEN** 再次提交备注
- **THEN** 覆盖原备注

#### Scenario: 清除

- **WHEN** 提交空备注
- **THEN** 删除记录并返回空字符串

#### Scenario: 非好友

- **WHEN** 对非好友提交备注
- **THEN** 返回 404

#### Scenario: 长度

- **WHEN** 备注超过 256 字符
- **THEN** 返回 422

#### Scenario: 隐私

- **WHEN** 查询备注列表
- **THEN** 只返回当前用户自己的记录

#### Scenario: 多端

- **WHEN** 备注变更
- **THEN** 推送 `FRIEND_NOTE_UPDATE`
