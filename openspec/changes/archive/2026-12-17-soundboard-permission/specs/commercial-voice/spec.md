# Spec Delta

## ADDED Requirements

### Requirement: 音板播放权限

系统 SHALL 通过 `USE_SOUNDBOARD` 限制音板播放，并在服务端校验后才能播放。

#### Scenario: 默认允许

- **WHEN** 普通成员未额外配置权限
- **THEN** 因 `USE_SOUNDBOARD` 在基线中，可调用播放校验接口

#### Scenario: 权限拒绝

- **WHEN** 角色或频道覆盖拒绝 `USE_SOUNDBOARD`
- **THEN** 播放校验接口返回 403，客户端提示且不播放

#### Scenario: 非语音频道

- **WHEN** 在文字/论坛频道调用音板播放校验
- **THEN** 返回 404

#### Scenario: 音效不存在或异服

- **WHEN** 音效不存在或不属于当前服务器
- **THEN** 返回 404

#### Scenario: 权限接口

- **WHEN** 客户端读取 `/channels/{id}/voice/permissions`
- **THEN** 返回 `use_soundboard` 布尔值

#### Scenario: 客户端入口

- **WHEN** 当前成员无 `USE_SOUNDBOARD`
- **THEN** 语音房间隐藏音板入口，且直接调用播放客户端逻辑被服务端拒绝
