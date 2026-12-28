// A write to a source, from a component or a controller (D228). A write is a request: the value
// shown stays the one read back (useSystemValue), so a change made elsewhere and a refused change
// show the same way. What the hook adds is the last write's refusal, until the next write, and
// whether a write is in flight.
import { useCallback, useEffect, useRef, useState } from "react";
import { watch, write, type WriteResult } from "./family.ts";
import type { WritableSource } from "./sources.ts";

/** Why the last write did not happen: the service said no (in its own words), there was nothing
 *  to write to (no service, no output, no tool: nothing was sent), the value was not one the source
 *  takes, or nobody can say whether it happened. Of what the computer remembers, also: it was not
 *  kept (T1780). */
export type SystemRefusal = Extract<WriteResult, { kind: "refused" | "unavailable" | "invalid" | "notKept" | "unknown" }>;

export interface SystemWrite<W> {
  readonly set: (value: W) => void;
  /** The last write's refusal, until the next write. */
  readonly refusal: SystemRefusal | undefined;
  readonly isPending: boolean;
}

/** Writes to `source`. While it is mounted, the source's helper is kept running. */
export function useSystemWrite<T, W>(source: WritableSource<T, W>): SystemWrite<W> {
  const [refusal, setRefusal] = useState<SystemRefusal | undefined>(undefined);
  const [isPending, setIsPending] = useState(false);
  const latest = useRef(0);
  useEffect(() => watch(source, () => {}), [source]);
  const set = useCallback((value: W) => {
    const n = ++latest.current;
    setRefusal(undefined);
    setIsPending(true);
    void write(source, value).then((result) => {
      // Only the latest write's answer is shown: an earlier one's is old news.
      if (n !== latest.current) return;
      setIsPending(false);
      setRefusal(result.kind === "done" || result.kind === "superseded" ? undefined : result);
    });
  }, [source]);
  return { set, refusal, isPending };
}
