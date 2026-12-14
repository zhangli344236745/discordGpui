# Spec Delta

## ADDED Requirements

### Requirement: 文件夹多端实时同步

客户端 SHALL 在收到 `SERVER_FOLDERS_UPDATE` 后刷新文件夹。

#### Scenario: 其它设备修改

- **WHEN** 另一台设备创建、移动、折叠或删除文件夹
- **THEN** 本机无需重启即更新服务器栏

#### Scenario: 发起设备

- **WHEN** 本机完成文件夹修改
- **THEN** 收到事件后重新拉取，与服务端最终状态一致

#### Scenario: 拉取失败

- **WHEN** 事件后的拉取失败
- **THEN** 保留当前本地文件夹状态
