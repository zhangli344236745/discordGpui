# Spec Delta

## ADDED Requirements

### Requirement: 弹窗与面板英文化

客户端 SHALL 在 English 下翻译 UI 目录中的直接静态文案。

#### Scenario: 创建流程

- **WHEN** 打开创建服务器、频道、活动、投票或分组
- **THEN** 标题、按钮与提示使用英文

#### Scenario: 好友与搜索

- **WHEN** 使用好友、消息请求、搜索中心或快捷切换器
- **THEN** 固定文案与空状态使用英文

#### Scenario: 频道与服务器设置

- **WHEN** 打开频道/服务器设置与权限覆盖
- **THEN** 标签、按钮与说明使用英文

#### Scenario: 提醒与定时

- **WHEN** 使用提醒、定时消息、编辑历史或草稿
- **THEN** 固定文案使用英文

#### Scenario: 语音相关弹窗

- **WHEN** 使用屏幕选择、语音历史、摄像头预览或共享区域
- **THEN** 固定文案使用英文

#### Scenario: 未覆盖文案

- **WHEN** 字符串未收录
- **THEN** 回退中文，不影响功能
