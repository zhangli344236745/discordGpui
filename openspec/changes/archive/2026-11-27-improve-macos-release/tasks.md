# Tasks

## 1. 脚本

- [x] 1.1 默认 `voice-livekit`，复用 build-voice.sh
- [x] 1.2 `VOICE` / `STRIP` / `DMG` / `SIGN_IDENTITY` 开关
- [x] 1.3 版本号读取、产物命名、体积输出
- [x] 1.4 build-voice release 提示修正

## 2. 配套

- [x] 2.1 README 打包说明与实测体积
- [x] 2.2 `dist/` 加入 .gitignore

## 3. 验证

- [x] 3.1 `bash -n` 通过
- [x] 3.2 实际打包 x86_64 语音版
- [x] 3.3 `codesign --verify` 通过
- [x] 3.4 `openspec validate improve-macos-release --strict` 通过
