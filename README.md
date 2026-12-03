# DramaShell（自研壳）

自研短剧客户端。设计文档：`../自研短剧客户端设计文档.md`（架构、模块拆分、API 契约、排期、风险）。

- 许可证：MIT（本仓库）；品牌名 "DramaShell" 为占位。
- 技术栈：Tauri 2 + React 19 + TypeScript + Vite 7 + Tailwind 4 + Rust。
- 内容契约：自研 API 为主（M1 定义），MacCMS v10 经适配器兼容。
- 关键设计：变现逻辑全部在服务端；客户端只做权益展示与校验。

## 当前状态：M0 工程奠基

已完成：六端工程骨架、CI 门禁（tsc/vitest/vite + fmt/clippy/test/check）、
i18n 框架、埋点队列骨架、HMAC 请求签名（Rust 侧持密钥）、三环境基址预留。

未开始（按里程碑）：M1 内容浏览闭环 → M2 播放器 → M3 账号/权益/支付 →
M4 桌面端 → M5 TV → M6 内容保护与运营 → M7 上架合规。

## 本地运行

```sh
npm install
npm run dev          # 纯前端调试
npm run app:dev      # Tauri 桌面调试（需平台工具链）
```

Rust 签名密钥经构建期环境变量注入（CI secret），本地开发用占位值：

```sh
export DRAMASHELL_APP_ID=dev
export DRAMASHELL_APP_SECRET=dev-secret-placeholder
```

## 目录

```
src/            前端（app 装配 / features 业务 / shared 基础设施 / tv 电视版）
src-tauri/      Rust 核心层（api / net / telemetry；account/source/drm/media/updater 随里程碑启用）
.github/        CI 门禁
```

## 与 HGhubX 的关系

架构模式参考 HGhubX（Tauri 2 + 源插件 + MacCMS 兼容思路），**代码全部独立编写**，
不复制其源码；其许可证为 PolyForm Noncommercial（禁商），本仓库 MIT 自持。
