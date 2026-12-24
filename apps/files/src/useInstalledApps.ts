import { useCallback, useLayoutEffect, useMemo, useRef, useState, useSyncExternalStore } from "react";
import { startApp, type StartResult } from "@rouge-kit/apps";
import { controller } from "@rouge-kit/react";
import { apps, current, watch, type AppIconFile, type InstalledApps, type ServiceResult, type SystemValue } from "@rouge-kit/system";
import { appRemoval } from "./appRemoval.ts";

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

interface Removal {
  readonly read: (signal: AbortSignal) => Promise<ServiceResult<InstalledApps>>;
  readonly send: Parameters<typeof appRemoval>[0];
}

type RemovalModel = ReturnType<typeof appRemoval>;
type Question = ReturnType<RemovalModel["ask"]>;

interface Session {
  launch?: Launch;
  selection?: { readonly id: string; readonly retire: () => void };
}

export interface InstalledAppsController {
  readonly rows: SystemValue<readonly InstalledApp[]>;
  readonly launch: Launch | undefined;
  /** Call on every selection change. Only the returned action asks for an inventory. */
  readonly select: (row: InstalledApp | undefined) => (() => Promise<Question>) | undefined;
  readonly start: (row: InstalledApp) => Promise<void>;
}

// This list can start with the image alone. Absence says nothing about
// removal or saved data. Selection belongs to the table, keyed by id.
export const useInstalledApps = controller(function useInstalledApps(removal?: Removal): InstalledAppsController {
  const [launch, setLaunch] = useState<Launch>();
  const active = useRef<Session | undefined>(undefined);
  const binding = useRef<{ removal: Removal; model: RemovalModel } | undefined>(undefined);
  useLayoutEffect(() => {
    if (!removal) return;
    binding.current = { removal, model: appRemoval(removal.send) };
    return () => {
      binding.current = undefined;
      active.current?.selection?.retire();
    };
  }, [removal]);

  // An id can disappear and return between two renders. Retire its reply
  // at the first missing report, even if React combines both updates.
  const subscribe = useCallback((notify: () => void) => {
    const session: Session = {};
    active.current = session;
    const stop = watch(apps.names, () => {
      const next = current(apps.names);
      if (session.launch && (next.kind !== "value" || next.value.apps.get(session.launch.id)?.isUnlisted !== false)) {
        session.launch = undefined;
        setLaunch(undefined);
      }
      if (session.selection) {
        const app = next.kind === "value" && next.value.apps.get(session.selection.id);
        if (!app || app.isUnlisted || app.isSystem) session.selection.retire();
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

  const isCurrent = (row: InstalledApp) =>
    current(apps.names) === source && rows.kind === "value" && rows.value.includes(row);

  const select = (row: InstalledApp | undefined) => {
    const session = active.current;
    if (!session || !removal || binding.current?.removal !== removal) return;
    const { model } = binding.current;
    session.selection?.retire();
    if (!row || row.isSystemApp || !isCurrent(row)) return;

    // Even another visit to this very row must retire a pending List and both choices.
    const visit = new AbortController();
    session.selection = {
      id: row.id,
      retire() {
        session.selection = undefined;
        model.observe(undefined);
        visit.abort();
      },
    };
    let reading = false;
    return async () => {
      if (visit.signal.aborted || reading) return;
      reading = true;
      const accept = model.beginList();
      let result: ServiceResult<InstalledApps>;
      try {
        result = await removal.read(visit.signal);
      } catch {
        accept(undefined);
        return;
      } finally {
        reading = false;
      }
      if (visit.signal.aborted) return;
      const app = result.kind === "done" && result.value.apps.find(item => item.id === row.id);
      accept(app ? { ...app, isInstalled: true, isSystemApp: row.isSystemApp } : undefined);
      return model.ask();
    };
  };

  // A double press supplies the row itself, even before selection renders.
  // A newer press retires the older reply without canceling its delivery.
  const start = async (row: InstalledApp) => {
    const session = active.current;
    if (!session || !isCurrent(row)
      || session.launch !== launch || (launch?.id === row.id && launch.result.kind === "starting")) {
      return;
    }
    const { id } = row;
    const abort = new AbortController();
    const cancel = () => {
      if (active.current === session && session.launch === job) abort.abort();
    };
    const job: Launch = { id, result: { kind: "starting", cancel } };
    session.launch = job;
    setLaunch(job);
    let result: Launch["result"];
    try {
      result = await startApp(id, { signal: abort.signal });
    } catch {
      result = { kind: "unavailable" };
    }
    if (active.current === session && session.launch === job) {
      session.launch = { id, result };
      setLaunch(session.launch);
    }
  };

  return { rows, launch, select, start };
});
