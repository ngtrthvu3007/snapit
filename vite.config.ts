import { defineConfig } from "vite";

export default defineConfig({
  // one page per window type: capture overlay and hotkey settings
  build: {
    rollupOptions: { input: { overlay: "index.html", settings: "settings.html" } },
  },
  // keep Rust errors visible
  clearScreen: false,
  // Tauri needs a fixed port (devUrl); don't watch src-tauri
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
});
