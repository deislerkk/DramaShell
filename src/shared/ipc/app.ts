import { invoke } from "@tauri-apps/api/core";

/** Rust 命令返回结构约定：错误统一为 Result<T, ApiError>。 */
export interface ApiError {
  code: string;
  message: string;
}

export async function appInfo(): Promise<{ name: string; version: string }> {
  return invoke("app_info");
}

/** 请求签名：密钥保存在 Rust 侧，前端只传待签文本。见 src-tauri/src/api/sign.rs */
export async function apiSign(canonical: string): Promise<string> {
  return invoke("api_sign", { canonical });
}
