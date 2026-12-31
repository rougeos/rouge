// The default sound output's copy in the desktop's database, and what reads it: the one writer of the
// table `soundOutput`, and the controller of the parts that show or act on the output (T1864). The
// sound server stays the source of truth: a change is a request to it (`useSystemWrite`), and the table
// shows what comes back.
//
// The table has one row from before the first read on, which holds what `useSystemValue` would say,
// "unknown" and "noService" included: no reader makes a value of its own from a missing row. Where the
// helper ends, the value is unknown and the row says so. The first reader starts the writer, which then
// follows the value for as long as the program runs. No file is behind the table, and what the output
// plays (`sound.levels`) is not in it.
import { useMemo } from "react";
import { useLiveQuery } from "@rouge-kit/live-query";
import { controller } from "@rouge-kit/react";
import { current, sound, watch, type SoundOutput, type SystemValue } from "@rouge-kit/system";
import { memoryTable } from "./index.ts";

//
// Types.
//

interface SoundOutputRow {
  readonly id: number;
  readonly kind: SystemValue<SoundOutput>["kind"];
  /** The rest is null where `kind` is not "value", and where the sound server does not say. */
  readonly isPresent: 0 | 1 | null;
  readonly name: string | null;
  readonly deviceKind: SoundOutput["kind"] | null;
  readonly deviceNumber: number | null;
  readonly volume: number | null;
  readonly isMuted: 0 | 1 | null;
}

//
// Writer.
//

let isFollowed = false;

function follow(): void {
  if (isFollowed) {
    return;
  }
  isFollowed = true;
  const store = memoryTable({ name: "soundOutput", columns: "id INTEGER PRIMARY KEY, kind TEXT NOT NULL, isPresent INTEGER, name TEXT, deviceKind TEXT, deviceNumber INTEGER, volume REAL, isMuted INTEGER" });
  const write = () => {
    const now = current(sound.output);
    const output = now.kind === "value" ? now.value : undefined;
    store.put("soundOutput", {
      id: 1,
      kind: now.kind,
      isPresent: output === undefined ? null : Number(output.isPresent),
      name: output?.name ?? null,
      deviceKind: output?.kind ?? null,
      deviceNumber: output?.number ?? null,
      volume: output?.volume ?? null,
      isMuted: output?.isMuted === undefined ? null : Number(output.isMuted),
    });
  };
  watch(sound.output, write);
  // What it says now, before it has changed.
  write();
}

//
// Controller.
//

export const useSoundOutput = controller(function useSoundOutput(): SystemValue<SoundOutput> {
  // Before the first query: it makes the table.
  follow();
  const [row] = useLiveQuery<SoundOutputRow>("SELECT * FROM soundOutput", [], ["soundOutput"]);
  return useMemo((): SystemValue<SoundOutput> => {
    const { kind, isPresent, name, deviceKind, deviceNumber, volume, isMuted } = row!;
    return kind === "value"
      ? { kind, value: {
          isPresent: isPresent === 1, name: name ?? undefined, kind: deviceKind ?? undefined, number: deviceNumber ?? undefined,
          volume: volume ?? undefined, isMuted: isMuted === null ? undefined : isMuted === 1,
        } }
      : { kind };
  }, [row]);
});
