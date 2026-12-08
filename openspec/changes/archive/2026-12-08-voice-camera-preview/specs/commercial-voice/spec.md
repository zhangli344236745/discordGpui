# Spec Delta

## ADDED Requirements

### Requirement: 加入前摄像头预览

系统 SHALL 允许用户在不加入语音频道时预览本端摄像头。

#### Scenario: 打开预览

- **WHEN** 用户在设置页点击摄像头「预览」
- **THEN** 打开实时预览弹层并开始采集，不发布任何轨道

#### Scenario: 权限失败

- **WHEN** 摄像头权限被拒绝或设备不可用
- **THEN** 弹层显示错误原因，不建立预览会话

#### Scenario: 切换设备

- **WHEN** 预览中切换摄像头
- **THEN** 停止旧采集并以新设备重启预览

#### Scenario: 切换画质

- **WHEN** 预览中切换画质
- **THEN** 以新预设重启采集并显示实际分辨率

#### Scenario: 镜像

- **WHEN** 本端预览显示画面
- **THEN** 画面水平镜像

#### Scenario: 加入语音

- **WHEN** 用户加入语音
- **THEN** 独立预览自动关闭，只保留语音房间内预览

#### Scenario: 语音中打开

- **WHEN** 用户已在语音中仍请求独立预览
- **THEN** 提示改用语音房间，不启动第二个摄像头会话

#### Scenario: 平台限制

- **WHEN** 平台没有原生摄像头采集
- **THEN** 返回不支持提示
