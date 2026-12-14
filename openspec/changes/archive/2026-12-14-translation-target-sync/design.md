# Design

- 服务端只接受空、zh/en/ja/ko/fr/de/es/ru。
- 客户端打开语言页时 GET 覆盖本地；本地偏好仍作为离线回退。
- PATCH 失败时保留本地并显示提示。
