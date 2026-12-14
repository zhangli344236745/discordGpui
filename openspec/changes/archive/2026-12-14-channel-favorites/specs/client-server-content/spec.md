# Spec Delta

## ADDED Requirements

### Requirement: 频道收藏

客户端 SHALL 支持收藏服务器频道并在侧栏置顶展示。

#### Scenario: 收藏

- **WHEN** 在频道菜单点击「收藏频道」
- **THEN** 侧栏「收藏」区出现该频道

#### Scenario: 取消

- **WHEN** 点击「取消收藏频道」
- **THEN** 从收藏区移除

#### Scenario: 展示

- **WHEN** 收藏频道有未读或静音
- **THEN** 收藏行同样显示角标与静音图标

#### Scenario: 导航

- **WHEN** 点击收藏的文字/语音频道
- **THEN** 与普通频道一致切换或加入语音

#### Scenario: 失败

- **WHEN** 同步失败
- **THEN** 回滚并在侧栏提示

#### Scenario: 离线

- **WHEN** 离线收藏/取消
- **THEN** 保留在本地快照
