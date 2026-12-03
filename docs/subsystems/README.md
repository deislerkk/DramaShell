# 子系统参考

这些页面描述**当前代码的实际行为**，不是提案或路线图。改动前先读要触碰的子系统页，
再沿"事实来源"核对代码。历史排查记录放 [docs/investigations/](../investigations/)，
操作与复核记录放 [docs/operations/](../operations/)。

先按功能找文件时，读 [docs/architecture.md](../architecture.md)。前端按 `app/features/shared`
归组；本页按运行时职责索引，同一职责可能跨前端功能目录和 Rust 模块。

| 子系统 | 页面 | 主要边界 | 里程碑 |
| --- | --- | --- | --- |
| 网络与签名 | [network-signing.md](network-signing.md) | API 基址三环境、HMAC 签名、超时/重试/错误码 | M0 签名骨架 / M1 net 实现 |
| 存储与会话 | [storage.md](storage.md) | `dramashell_*` 键、会话作用域、迁移 | M1 / M3 |
| 源插件与 MacCMS | [source-plugins.md](source-plugins.md) | 受限沙箱、MacCMS v10 翻译、订阅导入 | M1 |
| 播放 | [playback.md](playback.md) | HLS、试看门、断点续看、平台媒体桥 | M2 |
| 权益与支付 | [entitlement.md](entitlement.md) | 权益快照、订阅/解锁、订单、设备绑定 | M3 |
| 内容保护 | [content-protection.md](content-protection.md) | 签名 URL、AES-128 key、水印 | M6 |
| 构建与发布 | [build-release.md](build-release.md) | 版本同步、CI、六端产物 | M7 |

## 更新规则

只写当前行为；提案写进 issue/PR，不混进这里。行为、接口、状态转换、兼容性或失败行为改变时，
**同一个 PR** 必须更新 owning page；纯内部重构不改变契约则不需要改 prose，但需更新失效链接与验证命令。
