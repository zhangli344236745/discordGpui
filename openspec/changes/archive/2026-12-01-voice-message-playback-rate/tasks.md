# Tasks

## 1. 播放引擎

- [x] 1.1 `play_remote_controlled` 支持 `rate` 与 `atempo`
- [x] 1.2 速度滤镜构造单测

## 2. 客户端状态

- [x] 2.1 全局默认速度与播放状态速度
- [x] 2.2 播放中切换从当前位置重启
- [x] 2.3 暂停中切换只更新速度
- [x] 2.4 进度/波形/结束判断按速度折算
- [x] 2.5 seek 与续播携带速度

## 3. UI

- [x] 3.1 语音卡片速度按钮
- [x] 3.2 速度文案与循环档位

## 4. 验证

- [x] 4.1 `cargo test`
- [x] 4.2 `cargo check`
- [x] 4.3 `build-voice.sh`
- [x] 4.4 client-e2e
- [x] 4.5 `openspec validate --all --strict`
