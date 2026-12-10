import { defineConfig } from "vite";

// In development, forward API calls to the axum server (`cargo run --bin server`).
export default defineConfig({
  server: {
    proxy: { "/api": "http://127.0.0.1:3000" },
  },
});
