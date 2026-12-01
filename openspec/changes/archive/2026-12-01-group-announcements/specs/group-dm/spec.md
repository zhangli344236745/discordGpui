# Spec Delta

## ADDED Requirements

### Requirement: 群组公告

群组私信 SHALL 支持群公告；仅群主可设置或清空，所有成员 MUST 能看到最新公告。

#### Scenario: 群主设置公告

- **WHEN** 群主提交非空公告
- **THEN** 公告保存并在所有成员的群组摘要与聊天顶部展示

#### Scenario: 群主清空公告

- **WHEN** 群主提交空公告
- **THEN** 公告、更新人与更新时间被清空，横幅消失

#### Scenario: 非群主修改

- **WHEN** 非群主调用公告接口
- **THEN** 返回 404，公告保持不变

#### Scenario: 长度限制

- **WHEN** 公告超过 1000 字
- **THEN** 服务端返回校验错误

#### Scenario: 实时同步

- **WHEN** 群主保存公告
- **THEN** 在线成员通过 `GROUP_DM_UPDATE` 立即更新横幅，无需刷新

#### Scenario: 群组信息编辑

- **WHEN** 群主打开群组信息
- **THEN** 可编辑并保存公告；非群主只读
