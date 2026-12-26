// Files with no display, for the desktop's portal service to be checked against the real half of this package: it
// owns Files' name on the session bus and shows no dialog. The request's title says what the person does:
//
//   ["a", "b c"]   chooses these in the request's folder, in the filter it begins with
//   cancel         cancels
//   anything else  leaves the dialog open
//
//   node files.mjs      (the native module: KIT_ADDON, or the workspace's build)
//
// It writes "ready", then a line of JSON for each request, for what its choice came to and for its end.
import { loadHost } from "@rouge-kit/react/platform";
import { serveFileRequests } from "../src/index.ts";
import { picked } from "./picked.mjs";

const say = (line) => process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);
const open = new Set();

const how = loadHost().claimInstance("com.rougeos.Files", [], true, true, false);
if (how !== "first") throw new Error(`the name is not free: ${how}`);
serveFileRequests({
  serves: ["openFiles", "openSeveralFiles", "save", "filters"],
  active: () => [...open].map((id) => ({ id, isWaitingForPerson: true })),
  choose: async (request, { signal, pinChoice }) => {
    const { id, title = "" } = request;
    open.add(id);
    say({ request });
    try {
      if (title === "cancel") return { kind: "canceled" };
      if (!title.startsWith("[")) await new Promise((resolve) => signal.addEventListener("abort", resolve));
      if (signal.aborted) return { kind: "canceled" };
      const result = await pinChoice(await picked(request.folder, JSON.parse(title)));
      say({ id, pin: result.kind });
      return result.kind === "pinned" ? { kind: "chosen", choice: result.choice, filter: request.filter } : { kind: "canceled" };
    } finally {
      open.delete(id);
      say({ id, ended: signal.aborted ? "by the desktop" : "by the person" });
    }
  },
});
loadHost().appLoaded?.(true);
say("ready");
