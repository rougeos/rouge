import { useMemo, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  apps, current, useSystemValue, type AppCopy, type forceQuit, type quit, type QuitAnswering, type SystemValue,
} from "@rouge-kit/system";
import { useRunningApps, type RunningApp } from "./useRunningApps.ts";

export interface Launch {
  /** Stable for the whole launch, even if the original unit has exited. */
  readonly id: string;
  /** Only these unit starts are still live, including any joined sandbox. */
  readonly starts: readonly string[];
  readonly name: string;
  /** Milliseconds since 1970, where known. */
  readonly startedAt: number | undefined;
  readonly cpu: number | undefined;
  readonly memoryBytes: number | undefined;
}

export interface AppGroup extends RunningApp {
  readonly launches?: readonly Launch[];
  /** A helper cannot be assigned to one copy. Only the whole group can be targeted. */
  readonly isLaunchUnsure?: boolean;
}

export interface TaskManagerActions {
  readonly quit: typeof quit;
  readonly forceQuit: typeof forceQuit;
}

interface QuitTarget {
  readonly app: RunningApp["app"];
  readonly launches: readonly Launch[];
  readonly isGroup: boolean;
}

type QuitStatus = "asking" | "forcing" | "asked" | "askedToClose" | "kept" | "gone" | "noWindow" | "noWindowsToClose" | "refused"
  | "unavailable" | "unknown" | "partial" | "changed" | "stillOpen" | "notAnswering" | "groupNotAnswering";

interface QuitRequest {
  readonly target: QuitTarget;
  readonly status: QuitStatus;
  readonly staysWithoutWindow?: boolean;
  readonly kept?: ReadonlyMap<string, QuitAnswering>;
}

export interface TaskManagerData {
  readonly activity: SystemValue<readonly AppGroup[]>;
  readonly isSample: boolean;
  readonly request?: { readonly name: string; readonly status: QuitStatus };
  readonly onQuit?: (target: QuitTarget, mode: "quit" | "force") => void;
  readonly clearRequest?: () => void;
}

// A surviving launch must retain its exact set of live units, in any order.
export function includesLaunches(group: readonly Launch[], launches: readonly Launch[]) {
  return launches.every(copy => group.some(other =>
    other.id === copy.id && other.starts.length === copy.starts.length && copy.starts.every(start => other.starts.includes(start))));
}

export function sameLaunches(a: readonly Launch[], b: readonly Launch[]) {
  return a.length === b.length && includesLaunches(b, a);
}

// The same launches, none of which lost a unit. An app's sandbox is told a moment after its launch.
export function growsFrom(group: readonly Launch[], launches: readonly Launch[]) {
  return group.length === launches.length && launches.every(copy => group.some(other =>
    other.id === copy.id && copy.starts.every(start => other.starts.includes(start))));
}

function launchesOf(group: readonly AppCopy[]) {
  const starts = group.flatMap(copy => copy.starts);
  if (!group.length || group.some(copy => !copy.start || !copy.starts.length) || starts.some(start => !start)
    || new Set(starts).size !== starts.length) {
    return undefined;
  }
  // Separate surviving scopes may retain the same launch ID. Their units
  // are distinct, but they must not create two children with the same key.
  const isLaunchUnsure = group.some(copy => copy.isLaunchUnsure) || new Set(group.map(copy => copy.start)).size !== group.length;
  const launches = group.map(copy => ({
    id: copy.start,
    starts: copy.starts,
    name: copy.name || copy.id,
    startedAt: copy.startedAt,
    cpu: copy.cpu,
    memoryBytes: copy.memory,
  }));
  return { launches, isLaunchUnsure };
}

async function send(
  actions: TaskManagerActions,
  launches: readonly Launch[],
  mode: "quit" | "force",
  onKept: (copy: Pick<AppCopy, "starts">, answering: QuitAnswering) => void,
): Promise<QuitStatus | undefined> {
  if (mode === "quit") {
    const replies = await actions.quit(launches.map(({ starts }) => ({ starts })), onKept);
    if (replies.length !== launches.length) {
      return "unknown";
    }
    return replies.every(reply => reply === replies[0]) ? replies[0] : "partial";
  }

  // Wait for every unit even if one failed. Never retry an uncertain result.
  const starts = new Set(launches.flatMap(copy => copy.starts));
  const replies = await Promise.allSettled([...starts].map(async start => actions.forceQuit(start)));
  const results = replies.map(reply => reply.status === "fulfilled" ? reply.value.kind : "unknown");
  if (results.includes("unknown")) {
    return "unknown";
  }
  if (results.every(kind => kind === "done")) {
    return undefined;
  }
  if (results.includes("done")) {
    return "partial";
  }
  return results.every(kind => kind === "unavailable") ? "unavailable" : "refused";
}

export const useTaskManager = controller(function useTaskManager(actions?: TaskManagerActions): TaskManagerData {
  const running = useRunningApps();
  const copies = useSystemValue(apps.copies);
  const isPending = useRef(false);
  const [request, setRequest] = useState<QuitRequest>();

  const activity = useMemo<TaskManagerData["activity"]>(() => {
    if (running.activity.kind !== "value" || copies.kind !== "value") {
      return running.activity;
    }

    const byApp = new Map<string, AppCopy[]>();
    copies.value.copies.forEach(copy => {
      const group = byApp.get(copy.id);
      if (group) {
        group.push(copy);
      } else {
        byApp.set(copy.id, [copy]);
      }
    });

    // Only apps.running decides membership and totals. Never count a partial
    // group or attribute the installed app's current name to an older launch.
    const groups = running.activity.value.map((row): AppGroup => {
      const group = byApp.get(row.app.id) ?? [];
      const details = launchesOf(group);
      if (!details) {
        return row;
      }
      const { launches, isLaunchUnsure } = details;
      if (isLaunchUnsure) {
        return { ...row, launches, isLaunchUnsure: true };
      }
      // A single copy has no child row. Keep its original label here and
      // never show the icon of a replacement installation (T2233).
      const app = group.length === 1 ? {
        id: row.app.id,
        name: launches[0].name,
        icon: group[0].isInstalled === false ? undefined : row.app.icon,
      } : row.app;
      return { ...row, app, launches };
    });
    return { kind: "value", value: groups };
  }, [running, copies]);

  const onQuit: TaskManagerData["onQuit"] = (target, mode) => {
    if (!actions || isPending.current || !target.launches.length) {
      return;
    }
    // The feed can change between a press and the next render. Use it only
    // to reject a stale choice. Never substitute a launch from the new feed.
    const latest = current(apps.copies);
    const totals = current(apps.running);
    if (latest.kind !== "value" || totals.kind !== "value") {
      setRequest({ target, status: "unavailable" });
      return;
    }
    const appCopies = latest.value.copies.filter(copy => copy.id === target.app.id);
    const group = launchesOf(appCopies);
    const chosen = target.isGroup ? group?.launches : group?.launches.filter(copy => copy.id === target.launches[0].id);
    if (!totals.value.some(row => row.id === target.app.id) || !chosen || !sameLaunches(target.launches, chosen)
      || (!target.isGroup && group?.isLaunchUnsure)) {
      setRequest({ target, status: "changed" });
      return;
    }
    // Only the current installation's declaration describes it. Keep the
    // answer from this press even if another version takes its place.
    const names = mode === "quit" ? current(apps.names) : undefined;
    const staysWithoutWindow = names?.kind === "value" && names.value.apps.get(target.app.id)?.staysWithoutWindow === true
      && appCopies.every(copy => (!target.isGroup && copy.start !== target.launches[0].id) || copy.isInstalled === true);
    isPending.current = true;
    setRequest({ target, status: mode === "quit" ? "asking" : "forcing", staysWithoutWindow });
    // Kit returns the copy we sent, before or after the initial reply. Its
    // first unit is unique within this request, even if two scopes share a launch.
    const onKept = ({ starts }: Pick<AppCopy, "starts">, answering: QuitAnswering) => {
      setRequest(previous => previous?.target === target
        ? { ...previous, kept: new Map(previous.kept).set(starts[0], answering) } : previous);
    };
    void send(actions, target.launches, mode, onKept).catch(() => "unknown" as const).then(status => {
      isPending.current = false;
      setRequest(previous => status && { ...previous, target, status });
    });
  };

  let status = request?.status;
  if (request && (status === "asked" || status === "partial" || (status === "noWindow" && request.staysWithoutWindow))) {
    // A sandbox can keep the original launch ID after its launcher exits.
    const liveStarts = copies.kind === "value"
      ? new Set(copies.value.copies.flatMap(copy => [copy.start, ...copy.starts])) : undefined;
    const live = request.target.launches.filter(launch => !liveStarts || launch.starts.some(start => liveStarts.has(start)));
    const answers = live.map(launch => request.kept?.get(launch.starts[0]));
    if (answers.includes("notAnswering")) {
      status = live.length > 1 ? "groupNotAnswering" : "notAnswering";
    } else if (answers.includes("unknown")) {
      status = "stillOpen";
    } else if (status !== "partial" && request.staysWithoutWindow) {
      status = !live.length ? undefined : status === "noWindow" ? "noWindowsToClose" : "askedToClose";
    } else if (status === "asked") {
      status = !live.length ? undefined : answers.includes("answering") ? "kept" : "asked";
    }
  }
  return {
    activity,
    isSample: false,
    request: request && status ? { name: request.target.app.name, status } : undefined,
    onQuit: actions && onQuit,
    clearRequest: () => {
      if (!isPending.current) {
        setRequest(undefined);
      }
    },
  };
});
