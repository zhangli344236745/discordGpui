# Tasks

## 1. 存储

- [x] 1.1 暴露 `NetClient::session_file`
- [x] 1.2 按用户 id 生成 `scroll-memory-*.json`
- [x] 1.3 保存（建目录、0600）与读取（损坏降级）helper

## 2. 接线

- [x] 2.1 启动水合后加载再定位
- [x] 2.2 记录/清除/跳最新时写回
- [x] 2.3 退出登录保留文件、清内存

## 3. 验证

- [x] 3.1 `cargo test` 通过（文件往返单测）
- [x] 3.2 `client-e2e.sh` 13 项不回归
- [x] 3.3 `openspec validate persist-scroll-memory --strict` 通过
