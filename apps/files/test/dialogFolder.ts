// Test entry only (test/dialog_folder.py, T3241): the Files session as the desktop's portal asks it,
// one dialog after another for the apps named in FILES_REQUESTS.
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const root = process.env.FILES_TRIAL;
if (!root || root !== process.env.HOME || process.platform !== "linux") {
  throw new Error("Missing generated test Home");
}
const note = (event: object) => appendFileSync(join(root, "events"), JSON.stringify(event) + "\n");
const requests = JSON.parse(process.env.FILES_REQUESTS!) as readonly { app: string; name?: string; kind?: string }[];

await startFiles(join(root, "files"), await openFilesDb(), undefined, undefined, undefined, undefined, server => {
  const ask = async () => {
    for (const [i, { app, name, kind }] of requests.entries()) {
      note({ asked: i });
      const filters = kind ? [{ name: kind, kinds: [kind], patterns: [] }] : [];
      const dialog = name
        ? { kind: "save" as const, name }
        : { kind: "open" as const, picks: "files" as const, allowsSeveral: false };
      const result = await server.choose(
        { ...dialog, app: { id: app, name: app }, filters, isModal: false, id: `${app}-${i}` } as never,
        {
          signal: new AbortController().signal,
          pinChoice: async picked => {
            note({ folder: Buffer.from(picked.folder).toString() });
            return { kind: "pinned", choice: {} as never };
          },
          releaseChoice: () => {},
        },
      );
      note({ result: result.kind });
    }
  };
  void ask();
  return () => {};
});
