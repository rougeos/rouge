// Test entry only (test/save_return.py, T3071): the Files session as the desktop's portal asks it,
// one Save dialog after another, each with what came of it in the events file.
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { openFilesDb } from "../src/openFilesDb.ts";
import { startFiles } from "../src/startFiles.tsx";

const root = process.env.FILES_TRIAL;
if (!root || root !== process.env.HOME || process.platform !== "linux") {
  throw new Error("Missing generated test Home");
}
const note = (event: object) => appendFileSync(join(root, "events"), JSON.stringify(event) + "\n");

await startFiles(join(root, "files"), await openFilesDb(), undefined, undefined, undefined, undefined, server => {
  const ask = async () => {
    for (let i = 0; i < 5; i++) {
      note({ asked: i });
      const result = await server.choose({ app: { name: "Mail" }, filters: [], isModal: false, kind: "save", id: `save-${i}`, name: "note.txt" }, {
        signal: new AbortController().signal,
        pinChoice: async picked => {
          note({ folder: Buffer.from(picked.folder).toString(), names: picked.items.map(item => Buffer.from(item.name).toString()) });
          return { kind: "pinned", choice: {} as never };
        },
        releaseChoice: () => {},
      });
      note({ result: result.kind });
    }
  };
  void ask();
  return () => {};
});
