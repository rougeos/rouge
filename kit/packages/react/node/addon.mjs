// Where the native module is: KIT_ADDON, or the workspace's build output
// (crates/node-host/build-addon.sh writes target/addon/kit_node_host.node).
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const NAME = "kit_node_host.node";

export function addonPath() {
  const env = process.env.KIT_ADDON;
  if (env) return env;
  const here = dirname(fileURLToPath(import.meta.url));
  for (const p of [join(here, "../../../target/addon", NAME), join(process.cwd(), "target/addon", NAME), join(process.cwd(), NAME)]) {
    if (existsSync(p)) return p;
  }
  throw new Error(`${NAME} not found (build it with crates/node-host/build-addon.sh, or set KIT_ADDON)`);
}
