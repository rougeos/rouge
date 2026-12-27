// Files with no display, for the desktop's portal service to be checked against the real half of this package: it
// owns Files' name on the session bus and shows no dialog. The request's title says what the person does:
//
//   ["a", "b c"]                         chooses these in the request's folder, in the filter it begins with, and
//                                        leaves the choice between reading only and saving as it is
//   {"names": ["a"], "access": "read"}   the same, and takes this one
//   cancel                               cancels
//   anything else                        leaves the dialog open
//
//   node files.mjs           (the native module: KIT_ADDON, or the workspace's build)
//   node files.mjs before    as an app from before folders and that choice (T1718)
//
// It writes "ready", then a line of JSON for each request, for what its choice came to and for its end.
import { loadHost } from "@rouge-kit/react/platform";
import { serveFileRequests } from "../src/index.ts";
import { picked } from "./picked.mjs";

const say = (line) => process.stdout.write(`${typeof line === "string" ? line : JSON.stringify(line)}\n`);
const open = new Set();

const how = loadHost().claimInstance("com.rougeos.Files", [], true, true, false);
if (how !== "first") throw new Error(`the name is not free: ${how}`);
const isBefore = process.argv[2] === "before";
serveFileRequests({
  serves: ["openFiles", "openSeveralFiles", "save", "filters", ...(isBefore ? [] : ["openFolders", "openSeveralFolders", "access"])],
  active: () => [...open].map((id) => ({ id, isWaitingForPerson: true })),
  choose: async (request, { signal, pinChoice }) => {
    const { id, title = "" } = request;
    open.add(id);
    say({ request });
    try {
      if (title === "cancel") return { kind: "canceled" };
      if (!/^[[{]/.test(title)) await new Promise((resolve) => signal.addEventListener("abort", resolve));
      if (signal.aborted) return { kind: "canceled" };
      const said = JSON.parse(title);
      const { names, access } = Array.isArray(said) ? { names: said, access: request.access } : said;
      const result = await pinChoice(await picked(request.folder, names));
      say({ id, pin: result.kind });
      if (result.kind !== "pinned") return { kind: "canceled" };
      return { kind: "chosen", choice: result.choice, filter: request.filter, ...(isBefore ? {} : { access }) };
    } finally {
      open.delete(id);
      say({ id, ended: signal.aborted ? "by the desktop" : "by the person" });
    }
  },
});
loadHost().appLoaded?.(true);
say("ready");
