# Design

- 本地脚本按 CI 顺序执行并在首个失败处退出；无需 Docker/Postgres。
- 迁移使用临时 SQLite 文件，结束自动清理，不污染开发库。
- 优先使用 `server/.venv`，没有虚拟环境时回退 `uv run`。
- OpenSpec 校验前清除代理变量，避免本地代理拦截 npx。
- `--full` 才构建真实音视频与跑 GUI e2e，默认门禁适合每次提交。
