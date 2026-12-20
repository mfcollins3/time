// Copyright 2026 Michael F. Collins, III
// Licensed under the Naked Time license. See LICENSE.md for details.

import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { viteSingleFile } from "vite-plugin-singlefile";
import { defineConfig } from "vitest/config";

// build.rs sets NAKED_TIME_APP_OUT_DIR so the single HTML file lands in
// Cargo's OUT_DIR, where the server embeds it.
export default defineConfig({
  plugins: [react(), viteSingleFile()],
  build: {
    outDir: process.env.NAKED_TIME_APP_OUT_DIR ?? resolve(import.meta.dirname, "dist"),
    emptyOutDir: false,
    rollupOptions: { input: "index.html" },
  },
  test: {
    environment: "jsdom",
    globals: false,
  },
});
