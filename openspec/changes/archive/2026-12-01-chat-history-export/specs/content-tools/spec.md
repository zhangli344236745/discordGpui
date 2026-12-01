# Spec Delta

## ADDED Requirements

### Requirement: 聊天记录导出

用户 SHALL 能把当前频道、私信或群组私信的聊天记录导出为 JSON；导出 MUST 遵循会话权限并包含未删除消息。

#### Scenario: 导出频道

- **WHEN** 有 `VIEW_CHANNEL` 权限的用户导出文字频道
- **THEN** 返回按时间正序的完整消息、频道信息与导出时间

#### Scenario: 导出私信

- **WHEN** 私信成员导出该私信
- **THEN** 返回双方消息与私信对象信息

#### Scenario: 导出群组

- **WHEN** 群组成员导出该群组
- **THEN** 返回群组消息与群组名称

#### Scenario: 越权导出

- **WHEN** 无 `VIEW_CHANNEL` 权限或非会话成员请求导出
- **THEN** 返回 404，不泄露会话内容

#### Scenario: 客户端保存

- **WHEN** 用户点击标题栏导出按钮并选择保存位置
- **THEN** 写入格式化 JSON，文件名包含会话类型、名称与时间戳

#### Scenario: 取消保存

- **WHEN** 用户在保存对话框中取消
- **THEN** 不发起导出请求，也不显示成功提示

#### Scenario: 离线导出

- **WHEN** 客户端处于离线/演示模式
- **THEN** 导出当前已加载消息快照，并标注为本地导出

#### Scenario: 导出失败

- **WHEN** 服务端请求失败或写盘失败
- **THEN** 显示失败提示，不生成半截文件
