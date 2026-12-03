# Spec Delta

## ADDED Requirements

### Requirement: 语音播放速度持久化

语音播放速度 SHALL 写入用户偏好并在下次启动恢复；非法值 MUST 回退到 1×。

#### Scenario: 重启恢复

- **WHEN** 用户设为 1.5× 后重启客户端
- **THEN** 默认播放速度为 1.5×

#### Scenario: 切换即保存

- **WHEN** 用户切换速度
- **THEN** 偏好文件写入对应百分比

#### Scenario: 非法值

- **WHEN** 偏好中的速度不是 50/100/150/200
- **THEN** 忽略该值并使用 1×
