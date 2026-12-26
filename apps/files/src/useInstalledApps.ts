import { useCallback, useContext, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { startApp, type StartResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { apps, current, watch, type AppIconFile, type SystemValue } from "@rouge-kit/system";
import type { removalSession } from "./appRemoval.ts";
import { FilesWindowContext } from "./useWindowState.ts";

export interface InstalledApp {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  readonly isSystemApp: boolean;
}

interface Launch {
  readonly id: string;
  readonly result: StartResult | { readonly kind: "starting"; readonly cancel: () => void } | { readonly kind: "unavailable" };
}

type Removal = ReturnType<typeof removalSession>;
type Selection = ReturnType<Removal["select"]>;

interface Session {
  launch?: Launch;
  selection?: Selection;
}

export interface InstalledAppsController {
  readonly rows: SystemValue<readonly InstalledApp[]>;
  readonly launch: Launch | undefined;
  /** Call on every selection change. Only the returned action asks for an inventory. */
  readonly select: (row: InstalledApp | undefined) => Selection["request"] | undefined;
  readonly start: (row: InstalledApp) => Promise<void>;
}

// This list can start with the image alone. Absence says nothing about
// removal or saved data. Selection belongs to the table, keyed by id.
export const useInstalledApps = controller(function useInstalledApps(removal?: Removal): InstalledAppsController {
  const closed = useContext(FilesWindowContext)?.closed;
  const owner = useRef(closed);
  const [last, setLast] = useState<{ closed: typeof closed; launch: Launch }>();
  const launch = last?.closed === closed ? last?.launch : undefined;
  const active = useRef<Session | undefined>(undefined);
  // Close can leave both the component and the saved row in place.
  // The next browser can even have the same key.
  const isOpen = () => owner.current === closed && !closed?.aborted;
  useLayoutEffect(() => {
    owner.current = closed;
    return () => {
      if (active.current) active.current.launch = undefined;
    };
  }, [closed]);

  const binding = useRef<Removal | undefined>(undefined);
  useLayoutEffect(() => {
    if (!removal || closed?.aborted) return;
    binding.current = removal;
    const retire = () => {
      binding.current = undefined;
      if (active.current) {
        active.current.selection?.retire();
        active.current.selection = undefined;
      }
    };
    closed?.addEventListener("abort", retire, { once: true });
    return () => {
      closed?.removeEventListener("abort", retire);
      retire();
    };
  }, [removal, closed]);

  // An id can disappear and return between two renders. Retire its reply
  // at the first missing report, even if React combines both updates.
  const subscribe = useCallback((notify: () => void) => {
    const session: Session = {};
    active.current = session;
    const stop = watch(apps.names, () => {
      const next = current(apps.names);
      if (session.launch && (next.kind !== "value" || next.value.apps.get(session.launch.id)?.isUnlisted !== false)) {
        session.launch = undefined;
        setLast(undefined);
      }
      if (session.selection) {
        const app = next.kind === "value" && next.value.apps.get(session.selection.id);
        if (!app || app.isUnlisted || app.isSystem) {
          session.selection.retire();
          session.selection = undefined;
        }
      }
      notify();
    });
    return () => {
      session.selection?.retire();
      active.current = undefined;
      stop();
    };
  }, []);
  const source = useSyncExternalStore(subscribe, () => current(apps.names));
  const rows = useMemo<SystemValue<readonly InstalledApp[]>>(() => {
    if (source.kind !== "value") return source;
    const { apps, names, icons } = source.value;
    const listed: InstalledApp[] = [];
    for (const [id, app] of apps) {
      if (!app.isUnlisted) {
        listed.push(Object.freeze({ id, name: names.get(id) || id, icon: icons.get(id), isSystemApp: app.isSystem }));
      }
    }
    return { kind: "value", value: Object.freeze(listed) };
  }, [source]);

  // A selection from the list still on screen can retire its question
  // until the replacement list commits, even if the reader is ahead.
  const displayed = useRef(rows);
  useLayoutEffect(() => {
    displayed.current = rows;
  }, [rows]);

  const isCurrent = (row: InstalledApp) =>
    current(apps.names) === source && rows.kind === "value" && rows.value.includes(row);

  const select = (row: InstalledApp | undefined) => {
    const session = active.current;
    if (!session || !isOpen() || !removal || binding.current !== removal || displayed.current !== rows) return;
    session.selection?.retire();
    session.selection = row && row.isSystemApp === false && isCurrent(row) ? removal.select(row.id) : undefined;
    return session.selection?.request;
  };

  // A double press supplies the row itself, even before selection renders.
  // A newer press retires the older reply without canceling its delivery.
  const start = async (row: InstalledApp) => {
    const session = active.current;
    if (!session || !isOpen() || !isCurrent(row)
      || session.launch !== launch || (launch?.id === row.id && launch.result.kind === "starting")) {
      return;
    }
    const { id } = row;
    const abort = new AbortController();
    const cancel = () => {
      if (isOpen() && active.current === session && session.launch === job) abort.abort();
    };
    const job: Launch = { id, result: { kind: "starting", cancel } };
    session.launch = job;
    setLast({ closed, launch: job });
    let result: Launch["result"];
    try {
      result = await startApp(id, { signal: abort.signal });
    } catch {
      result = { kind: "unavailable" };
    }
    if (isOpen() && active.current === session && session.launch === job) {
      session.launch = { id, result };
      setLast({ closed, launch: session.launch });
    }
  };

  return { rows, launch, select, start };
});
