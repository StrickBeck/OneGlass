import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Самодостаточная сборка для Docker: node server.js без node_modules.
  output: "standalone",
  poweredByHeader: false,
};

export default nextConfig;
