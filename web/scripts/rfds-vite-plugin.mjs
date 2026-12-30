// Vite plugin that generates RFD modules from ../decisions/ at build/dev start
// and regenerates automatically when decision files change during development.
import {dirname, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {generateRfds} from "./generate-rfds.mjs";

const scriptDir = dirname(fileURLToPath(import.meta.url));
const decisionsDir = resolve(scriptDir, "../../decisions");

export function rfdsPlugin() {
  let hasGenerated = false;

  return {
    name: "rouge-rfds-generator",
    buildStart() {
      if (!hasGenerated) {
        generateRfds();
        hasGenerated = true;
      }
    },
    configureServer(server) {
      generateRfds();
      hasGenerated = true;
      server.watcher.add(decisionsDir);

      const handleDecisionChange = filePath => {
        if (filePath.startsWith(decisionsDir) && filePath.endsWith(".md")) {
          generateRfds();
        }
      };

      server.watcher.on("add", handleDecisionChange);
      server.watcher.on("change", handleDecisionChange);
      server.watcher.on("unlink", handleDecisionChange);
    },
  };
}
