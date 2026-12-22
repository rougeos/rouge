// Synthetic Node peer. Build the fixture in memory using the workspace's own Kit and React.
// Only the fixture enters the bundle. stdin is data, never source.
import { buildSync } from "esbuild";
import { fileURLToPath } from "node:url";
import { receive } from "./lines.mjs";

const scenario = process.argv[2] ?? "confirm";
const bundle = buildSync({
  entryPoints: [fileURLToPath(new URL("./page.mjs", import.meta.url))],
  bundle: true, platform: "node", format: "esm", write: false, external: ["bun:*"],
  define: { "process.env.NODE_ENV": '"production"' },
});
const { mount } = await import("data:text/javascript;base64," + Buffer.from(bundle.outputFiles[0].contents).toString("base64"));

let revision = -1;
let isChecked = false;
const press = mount(scenario === "refuse", (snapshot) => {
  revision++;
  isChecked = snapshot.isChecked;
  process.stdout.write(JSON.stringify({ version: 1, revision, isChecked, status: snapshot.status }) + "\n");
});

receive(process.stdin, (event) => {
  if (event.version !== 1 || Object.keys(event).length !== 3 || event.revision !== revision ||
      event.isChecked !== !isChecked || revision < 0) {
    throw new Error("Unexpected change");
  }
  switch (scenario) {
    case "stall": return;
    case "crash": process.exit(1);
    case "invalid": process.stdout.write("broken\n"); return;
    case "incompatible":
      process.stdout.write(JSON.stringify({ version: 2, revision: revision + 1, isChecked: true, status: "on" }) + "\n");
      return;
    case "inconsistent":
      process.stdout.write(JSON.stringify({ version: 1, revision: revision + 1, isChecked: true, status: "off" }) + "\n");
      return;
    case "oversize": process.stdout.write("x".repeat(2048)); return;
    case "stale": process.stdout.write(JSON.stringify({ ...event, status: "on" }) + "\n"); return;
    default: press();
  }
}, () => process.exit(1));
