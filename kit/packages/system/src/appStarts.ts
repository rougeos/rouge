// What the desktop keeps of each app's start that it sees, for `apps.copies` (appCopies.ts): the name
// the app had then, and its desktop entry. The desktop's one program watches from sign-in, so what
// starts while it runs is seen; a start from before is not guessed at.
//
// The file is in the person's own runtime folder, and goes with the session. Another program of theirs
// could write it: what is in it is shown, and decides nothing.
import { entryOf, ownPlaces, readSeen, type CopiesPlaces, type SeenStart, type StartedRun } from "./appCopies.ts";

/** Takes each telling of the starts and of the names, and writes the file when what it holds changes. */
export function appStartsKeeper({ seenFile, dataFolders }: Pick<CopiesPlaces, "seenFile" | "dataFolders">) {
  let told: ReadonlySet<string> | undefined;
  /** Seen to begin, and not named yet. */
  const waiting = new Map<string, string>();
  let names: ReadonlyMap<string, string> | undefined;
  const kept = new Map<string, SeenStart>(readSeen(seenFile));
  let written: string | undefined;

  const write = () => {
    for (const [start, id] of waiting) {
      const name = names?.get(id);
      if (name === undefined) continue;
      waiting.delete(start);
      const entry = entryOf(dataFolders, id);
      kept.set(start, { name, ...(entry && { entry }) });
    }
    const text = JSON.stringify(Object.fromEntries(kept));
    if (text === written) return;
    const { writeFileSync, renameSync } = process.getBuiltinModule("node:fs");
    try {
      writeFileSync(`${seenFile}.new`, text, { mode: 0o600 });
      renameSync(`${seenFile}.new`, seenFile);
      written = text;
    } catch {
      // No runtime folder: copies are told with no name.
    }
  };

  return {
    runs: (runs: readonly StartedRun[]) => {
      const now = new Set(runs.map((run) => run.start));
      // What is there at the first telling began before anybody looked.
      if (told !== undefined) {
        for (const run of runs) if (!told.has(run.start)) waiting.set(run.start, run.id);
      }
      told = now;
      for (const start of [...kept.keys()]) if (!now.has(start)) kept.delete(start);
      for (const start of [...waiting.keys()]) if (!now.has(start)) waiting.delete(start);
      write();
    },
    names: (next: ReadonlyMap<string, string>) => {
      names = next;
      write();
    },
  };
}

export function ownAppStartsKeeper() {
  return appStartsKeeper(ownPlaces());
}
