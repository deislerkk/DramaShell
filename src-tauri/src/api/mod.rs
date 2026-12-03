//! 命令注册与请求签名（M0）。
//!
//! 签名规范见设计文档 §5.2：`HMAC-SHA256(app_secret, canonical)`。
//! 密钥通过构建期环境变量注入，编译进二进制：
//! - 本地开发/CI：未设置时回退占位值（仅用于联调，不可对外发布）
//! - 正式发布：CI secret 注入渠道级密钥（M7 起配合服务端吊销）

use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

const APP_ID: &str = match option_env!("DRAMASHELL_APP_ID") {
    Some(v) => v,
    None => "dev",
};
const APP_SECRET: &str = match option_env!("DRAMASHELL_APP_SECRET") {
    Some(v) => v,
    None => "dev-secret-placeholder",
};

#[tauri::command]
pub fn app_info() -> Result<AppInfo, String> {
    Ok(AppInfo {
        name: "DramaShell".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        app_id: APP_ID.into(),
    })
}

/// 对规范化请求串签名，返回十六进制 HMAC-SHA256。
/// canonical 由前端组装：`METHOD + "\n" + path + "\n" + timestamp + "\n" + nonce + "\n" + bodyHash`。
#[tauri::command]
pub fn api_sign(canonical: String) -> Result<String, String> {
    let mut mac = HmacSha256::new_from_slice(APP_SECRET.as_bytes())
        .map_err(|_| "hmac: invalid key length".to_string())?;
    mac.update(canonical.as_bytes());
    Ok(hex_encode(&mac.finalize().into_bytes()))
}

#[derive(serde::Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub app_id: String,
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_is_deterministic() {
        let a = api_sign("GET\n/api/v1/ping\n1700000000\nn1\n".into()).unwrap();
        let b = api_sign("GET\n/api/v1/ping\n1700000000\nn1\n".into()).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }
}
