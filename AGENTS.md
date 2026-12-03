# AGENTS.md —— 工程入口

开发者和 coding agent 开始任何改动前，先读本文件，再按 [docs/subsystems/](docs/subsystems/README.md)
定位要修改的子系统；当前行为、验证命令与变更协议以这两处为准。

## 统一入口

- `make check` 是本地统一门禁：前端 typecheck/test/build + Rust fmt/clippy/test/check。
- GitHub Actions（`.github/workflows/ci.yml`）是合并门禁，两者命令保持一致。
- 任何改变契约（IPC 命令、数据模型、存储键、错误码）的改动，必须同步更新对应子系统页。

## 迭代与版本标记（强制）

- 版本号按标准语义化版本（semver）从 0.1.0 起算：功能迭代升次版本，修复与纯 UI 调整升补丁版本。
- 每次迭代带版本标记；版本号五个位置同步：`package.json`、`src-tauri/tauri.conf.json`、
  `src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/tauri.tv.conf.json`（TV 独立版本线，M5 启用）。
- 版本标记、里程碑进度写入 [ROADMAP.md](ROADMAP.md)；发布说明模板见
  [docs/release-notes/TEMPLATE.md](docs/release-notes/TEMPLATE.md)。

## 目录约定

| 目录 | 内容 |
| --- | --- |
| `src/app/` | 应用装配、页面壳、启动门 |
| `src/features/` | 首页/播放/详情/搜索/账号/钱包/收藏/设置（按里程碑创建） |
| `src/shared/` | IPC、API 签名客户端、i18n、埋点、跨功能 UI |
| `src/tv/` | Android TV 专属界面（M5） |
| `src-tauri/src/` | Rust：net/api/account/source/drm/media/telemetry/updater |

## 关键约束

- **许可证卫生**：本仓库代码独立编写，只借鉴 HGhubX 的架构模式（分层、源插件思路、
  MacCMS 兼容格式），禁止复制其源码。HGhubX 许可证为 PolyForm Noncommercial。
- **密钥不进仓库**：`DRAMASHELL_APP_ID` / `DRAMASHELL_APP_SECRET` 经 CI secret 注入；
  本地回退占位值仅限联调。
- **存储键**：本地键统一 `dramashell_*` 前缀（后续变更需写迁移，见 docs/subsystems/storage）。
- **埋点**：事件经 `src/shared/telemetry` 队列上报，服务端接入前保持关闭。

## 验证命令

```sh
make check                        # 全部
npm run typecheck                 # 前端类型
npm run test                      # 前端单测（vitest）
cargo test --manifest-path src-tauri/Cargo.toml   # Rust 单测
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```
