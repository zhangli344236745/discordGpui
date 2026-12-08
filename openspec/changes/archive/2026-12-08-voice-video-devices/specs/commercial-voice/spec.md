# Spec Delta

## ADDED Requirements

### Requirement: 摄像头设备选择

系统 SHALL 枚举可用摄像头并允许用户选择，选择结果持久化。

#### Scenario: 枚举设备

- **WHEN** 用户连接语音
- **THEN** 客户端拉取摄像头列表并显示本地化名称

#### Scenario: 切换设备

- **WHEN** 用户切换摄像头且正在发布
- **THEN** 取消旧摄像头轨道并按新设备重新发布

#### Scenario: 记住选择

- **WHEN** 用户重新加入语音
- **THEN** 自动使用上次选择的摄像头

#### Scenario: 设备缺失

- **WHEN** 已保存的摄像头不存在
- **THEN** 回退到第一台可用摄像头或系统默认

#### Scenario: 平台限制

- **WHEN** 平台不支持摄像头发布
- **THEN** 设置页说明仅 macOS 提供原生采集

### Requirement: 摄像头画质

系统 SHALL 提供 480p、720p、1080p 三档采集画质，并按实际分辨率发布。

#### Scenario: 选择画质

- **WHEN** 用户切换画质
- **THEN** 以对应预设重建采集与发布

#### Scenario: 预设回退

- **WHEN** 设备不支持所选预设
- **THEN** 回退到可用预设，并展示实际分辨率

#### Scenario: 码率匹配

- **WHEN** 分辨率提高
- **THEN** 摄像头发布码率按像素量提高并受上限约束

#### Scenario: 弱网降档

- **WHEN** 网络质量下降
- **THEN** 摄像头以更低码率与帧率重新发布

### Requirement: 本端摄像头镜像

系统 SHALL 在本端摄像头预览中水平镜像画面。

#### Scenario: 自拍预览

- **WHEN** 本端摄像头画面显示在语音面板
- **THEN** 画面水平镜像

#### Scenario: 远端画面

- **WHEN** 显示其他参与者摄像头
- **THEN** 保持原始方向

#### Scenario: 屏幕共享

- **WHEN** 显示本端屏幕共享
- **THEN** 不做镜像
