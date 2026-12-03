# network-signing.md —— 网络与签名

## 责任与边界

负责 API 基址选择（dev/staging/prod 按渠道注入）、请求签名（HMAC-SHA256）、
统一超时/重试与错误码映射。不负责媒体字节（见 playback.md）。

## 事实来源

- 签名实现：`src-tauri/src/api/mod.rs` 的 `api_sign`；密钥经构建期环境变量
  `DRAMASHELL_APP_ID` / `DRAMASHELL_APP_SECRET` 注入（未设置回退占位值）。
- 前端调用：`src/shared/ipc/app.ts`；canonical 串格式：
  `METHOD + "\n" + path + "\n" + timestamp + "\n" + nonce + "\n" + bodyHash`。

## 当前行为（M0）

- 仅提供签名能力与 `app_info`；无网络请求（M1 引入 reqwest 客户端）。
- 占位密钥仅限联调，正式发布必须由 CI secret 注入渠道级密钥（M7 配合服务端吊销）。

## 约束

- 密钥不落仓库、不进前端包；日志脱敏（URL 查询、token、key 一律不写日志）。
