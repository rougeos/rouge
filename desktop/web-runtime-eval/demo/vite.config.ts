import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Relative base so the same build loads from file:// (Electron), from a local server (Chromium app
// windows) and from WebKit.
export default defineConfig({
  base: "./",
  plugins: [react(), tailwindcss()],
  build: { target: "es2022", outDir: "dist", assetsInlineLimit: 0 },
});
