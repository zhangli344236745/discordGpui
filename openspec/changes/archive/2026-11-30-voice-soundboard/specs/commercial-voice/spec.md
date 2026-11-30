# Spec Delta

## ADDED Requirements

### Requirement: 服务器音板

服务器 SHALL 支持管理短音频音效；成员在语音房间播放时 MUST 本地播放并通过 LiveKit 数据通道广播给同房间其他成员。

#### Scenario: 上传音效

- **WHEN** 管理员上传音频附件并命名
- **THEN** 服务端校验 `audio/*` 与 ≤2MB 后保存，列表返回名称、URL 与大小

#### Scenario: 重名音效

- **WHEN** 同一服务器上传同名音效
- **THEN** 返回 409，不覆盖已有音效

#### Scenario: 删除音效

- **WHEN** 管理员删除音效
- **THEN** 音效、附件记录与存储文件被删除

#### Scenario: 无权限管理

- **WHEN** 无 `MANAGE_CHANNELS` 的成员上传或删除
- **THEN** 返回 403

#### Scenario: 房间内播放

- **WHEN** 成员在语音房间点击音效
- **THEN** 本端立即播放，并向房间发布 `soundboard` 数据包

#### Scenario: 远端播放

- **WHEN** 客户端收到 `soundboard` 数据包
- **THEN** 下载并播放音频，同时显示「X 播放了音效」

#### Scenario: 空音板

- **WHEN** 服务器还没有音效
- **THEN** 房间音板显示空状态并提示到服务器设置上传
