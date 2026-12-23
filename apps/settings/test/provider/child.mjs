// Synthetic Node peer. Build the fixture in memory using the workspace's own Kit and React.
// Only the fixture enters the bundle. stdin is data, never source.
import { buildSync } from "esbuild";
import { fileURLToPath } from "node:url";

const bundle = buildSync({
  entryPoints: [fileURLToPath(new URL("./peer.mjs", import.meta.url))],
  bundle: true, platform: "node", format: "esm", write: false, external: ["bun:*"],
  define: { "process.env.NODE_ENV": '"production"' },
});
const bytes = Buffer.from(bundle.outputFiles[0].contents);
if (process.argv[2] === "--bundle") {
  process.stdout.write(bytes);
} else {
  await import("data:text/javascript;base64," + bytes.toString("base64"));
}
