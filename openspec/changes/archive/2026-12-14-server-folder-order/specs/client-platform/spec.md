# Spec Delta

## ADDED Requirements

### Requirement: 文件夹与成员排序

客户端 SHALL 支持调整文件夹顺序和文件夹内服务器顺序。

#### Scenario: 文件夹上移下移

- **WHEN** 点击文件夹的上移或下移
- **THEN** 顺序立即更新并同步服务端

#### Scenario: 成员排序

- **WHEN** 点击成员的上移或下移
- **THEN** 成员顺序与 server_ids 同步更新

#### Scenario: 移出与加入

- **WHEN** 点击移出或未加入服务器芯片
- **THEN** 成员移出原文件夹或追加到末尾

#### Scenario: 服务器栏

- **WHEN** 打开服务器栏
- **THEN** 文件夹按 position 排序，成员按保存顺序展示

#### Scenario: 同步失败

- **WHEN** 排序请求失败
- **THEN** 恢复排序前的本地状态并提示
