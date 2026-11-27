# Spec Delta

## ADDED Requirements

### Requirement: 偏好导出与导入

客户端 SHALL 允许用户把界面偏好（主题、通知、音量、显示选项）导出为 JSON，并从 JSON 导入；导入 MUST 只覆盖文件中存在的字段。

#### Scenario: 导出

- **WHEN** 用户点击「导出偏好」并选择路径
- **THEN** 生成包含 version、主题、通知、音量、显示选项的 JSON，并提示保存路径

#### Scenario: 导入

- **WHEN** 用户选择包含 `theme=light` 与 `input_volume=80` 的 JSON
- **THEN** 立即切换浅色主题并把输入音量设为 80，其它未提供字段保持不变

#### Scenario: 部分字段

- **WHEN** 导入文件只有 `notification_sound=false`
- **THEN** 只关闭提示音，不重置主题、音量等其它设置

#### Scenario: 音量越界

- **WHEN** 文件中的音量为 120
- **THEN** 导入后 clamp 到 100

#### Scenario: 非法文件

- **WHEN** 用户选择非 JSON 或损坏文件
- **THEN** 显示错误提示，现有设置不被修改

#### Scenario: 隐私范围

- **WHEN** 用户导出偏好
- **THEN** 文件不包含消息、频道、好友、令牌或服务器内容
