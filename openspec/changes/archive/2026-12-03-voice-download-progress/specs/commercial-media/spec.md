# Spec Delta

## ADDED Requirements

### Requirement: 语音下载进度与取消

语音下载 SHALL 显示真实进度并允许取消。

#### Scenario: 已知长度

- **WHEN** 下载响应带 Content-Length
- **THEN** 提示条显示百分比并随字节更新

#### Scenario: 未知长度

- **WHEN** 响应没有 Content-Length
- **THEN** 提示条显示已下载 KB

#### Scenario: 取消

- **WHEN** 用户点击取消
- **THEN** 读取在下个分块停止，提示已取消，不弹保存框

#### Scenario: 新下载

- **WHEN** 已有下载进行中又发起新下载
- **THEN** 旧任务被取消，只保留新任务状态

#### Scenario: 完成

- **WHEN** 下载完成
- **THEN** 清除进度状态并弹出保存对话框
