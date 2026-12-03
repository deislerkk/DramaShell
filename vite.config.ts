import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Tauri 开发约定：固定端口、不清屏；构建产物路径由 tauri.conf.json 的 frontendDist 指定。
export default defineConfig({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  resolve: {
    alias: {
      "@": "/src",
    },
  },
  server: {
    port: 1420,
    strictPort: true,
  },
  envPrefix: ["VITE_", "TAURI_"],
  build: {
    target: "es2022",
    minify: "esbuild",
    sourcemap: false,
    // M2 播放器引入 hls.js 后恢复分包：rollupOptions.output.manualChunks = { hls: ["hls.js"] }
  },
});
