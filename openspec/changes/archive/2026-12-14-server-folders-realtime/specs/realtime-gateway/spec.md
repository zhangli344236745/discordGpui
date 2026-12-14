# Spec Delta

## ADDED Requirements

### Requirement: 文件夹变更事件

网关 SHALL 在用户文件夹变更后推送 `SERVER_FOLDERS_UPDATE`。

#### Scenario: 新建

- **WHEN** 用户新建文件夹
- **THEN** 其在线设备收到 user scope 事件

#### Scenario: 修改

- **WHEN** 重命名、折叠或调整成员
- **THEN** 推送事件

#### Scenario: 排序

- **WHEN** 提交文件夹顺序
- **THEN** 推送事件

#### Scenario: 删除

- **WHEN** 删除文件夹
- **THEN** 推送事件

#### Scenario: 载荷

- **WHEN** 收到事件
- **THEN** 载荷为空对象，客户端自行拉取最新列表
