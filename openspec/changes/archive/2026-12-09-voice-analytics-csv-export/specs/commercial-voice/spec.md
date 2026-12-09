# Spec Delta

## ADDED Requirements

### Requirement: 语音统计导出

管理员 SHALL 能把当前时间范围的服务器语音使用统计导出为 CSV。

#### Scenario: 导出入口

- **WHEN** 管理员打开服务器设置「增长」页且已有语音统计
- **THEN** 语音使用卡片显示「导出 CSV」

#### Scenario: 导出内容

- **WHEN** 管理员点击「导出 CSV」并选择保存位置
- **THEN** 生成含表头、总计、每日趋势与频道排行的 CSV 文件

#### Scenario: 字段转义

- **WHEN** 频道名包含逗号、双引号或换行
- **THEN** 该字段按 CSV 规则加引号转义，不破坏列结构

#### Scenario: 无数据

- **WHEN** 当前没有可导出的语音统计
- **THEN** 提示暂无可导出内容且不弹出保存对话框

#### Scenario: 保存结果

- **WHEN** 文件写入成功或失败
- **THEN** 卡片内显示对应提示；取消保存时不提示
