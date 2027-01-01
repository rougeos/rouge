// A disk that cannot read the middle of one file.
import { execFileSync } from "node:child_process";
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { copy, home, say, words } from "./common.mjs";

const h = await home();
const r = await copy("/src/build/volumes/broken", "A", join(h, "To"));
say("read error:", r.kind, JSON.stringify(r.folder?.missing), r.folder?.copied, "of", r.folder?.total, "there:", readdirSync(join(h, "To/A")).join(), words(r));
process.exit(0);
