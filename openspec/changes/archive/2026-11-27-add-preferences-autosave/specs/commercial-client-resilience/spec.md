# Spec Delta

## ADDED Requirements

### Requirement: 偏好自动保存与恢复

客户端 SHALL 按账号自动保存主题、通知、音量与显示偏好，并在下次启动时恢复；导入偏好后 MUST 自动持久化。

#### Scenario: 修改后重启

- **WHEN** 用户切换到浅色主题、把输出音量调到 70
- **THEN** 关闭并重新启动客户端后仍是浅色主题、音量 70

#### Scenario: 导入后持久化

- **WHEN** 用户导入一份 `notification_sound=false` 的偏好
- **THEN** 当前生效，且后续重启仍保持关闭提示音

#### Scenario: 账号隔离

- **WHEN** 同一台机器切换不同账号
- **THEN** 各自读取自己的 `preferences-<用户 id>.json`，互不覆盖

#### Scenario: 首次启动

- **WHEN** 偏好文件不存在
- **THEN** 使用默认值，不报错；用户第一次修改后才写文件

#### Scenario: 文件损坏

- **WHEN** 偏好 JSON 无法解析
- **THEN** 视为没有偏好继续启动，现有默认值不被破坏
