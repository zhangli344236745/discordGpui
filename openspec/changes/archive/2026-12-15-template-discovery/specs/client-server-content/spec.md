# Spec Delta

## ADDED Requirements

### Requirement: 热门模板入口

客户端 SHALL 在新建服务器弹层展示热门模板。

#### Scenario: 打开弹层

- **WHEN** 在线打开新建服务器
- **THEN** 拉取并展示热门模板芯片

#### Scenario: 点击

- **WHEN** 点击热门模板
- **THEN** 填入模板码并展示结构预览

#### Scenario: 空目录

- **WHEN** 没有公开模板或离线
- **THEN** 隐藏该区域
