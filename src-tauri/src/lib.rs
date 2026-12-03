//! DramaShell 客户端核心层（M0 骨架）。
//!
//! 模块布局与里程碑归属见设计文档 §3.2：
//! - `net`       M1 起：HTTP 客户端、系统代理、DNS、重试
//! - `api`       M0：命令注册 + 请求签名（本文件为入口，签名见 `api/sign.rs`）
//! - `account`   M3：会话、token 刷新、设备绑定
//! - `source`    M1：源插件沙箱 + MacCMS 适配器
//! - `drm`       M6：播放 URL 签名、AES-128 key、水印
//! - `media`     M2：平台媒体桥
//! - `telemetry` M0：埋点事件接收（骨架）
//! - `updater`   M4：桌面端自更新

mod api;
mod net;
mod telemetry;
// M1+ 启用：mod account; mod source; mod drm; mod media; mod updater;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // M1 起：按渠道初始化 API 基址与网络客户端；此处仅演示状态管理。
            app.manage(AppState::default());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            api::app_info,
            api::api_sign,
            telemetry::telemetry_report,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// 全局状态：M1 起挂载 HTTP 客户端、会话存储、插件运行时。
#[derive(Default)]
pub struct AppState {
    // pub client: OnceCell<reqwest::Client>, // M1
    // pub session: SessionStore,             // M3
}
