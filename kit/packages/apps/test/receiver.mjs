// An app of ours as another app finds it on the session bus: its name owned and served by the
// native module, with no window (openFile.test.mjs starts it, and the bus does). It says on its
// output that it is there.
//
//   node receiver.mjs ID [--from-bus]
import { loadHost } from "@rouge-kit/react/platform";

const [id, fromBus] = process.argv.slice(2);
const how = loadHost().claimInstance(id, [], true, true, fromBus === "--from-bus");
// It has no code to load: a launch that started it is answered from here on.
loadHost().appLoaded?.(true);
process.stdout.write(`${how}\n`);
setInterval(() => {}, 1000);
