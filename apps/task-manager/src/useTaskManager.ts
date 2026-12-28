import { useMemo } from "react";
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue, type AppCopy, type SystemValue } from "@rouge-kit/system";
import { useRunningApps, type RunningApp } from "./useRunningApps.ts";

export interface Launch {
  readonly id: string;
  readonly name: string;
  /** Milliseconds since 1970, where known. */
  readonly startedAt: number | undefined;
  readonly cpu: number | undefined;
  readonly memoryBytes: number | undefined;
}

export interface AppGroup extends RunningApp {
  readonly launches?: readonly Launch[];
}

export interface TaskManagerData {
  readonly activity: SystemValue<readonly AppGroup[]>;
  readonly isSample: boolean;
  readonly quitSample?: (appId: string, launches: readonly Launch[]) => void;
}

export const useTaskManager = controller(function useTaskManager(): TaskManagerData {
  const running = useRunningApps();
  const copies = useSystemValue(apps.copies);

  return useMemo<TaskManagerData>(() => {
    if (running.activity.kind !== "value" || copies.kind !== "value") {
      return running;
    }

    // Kit joins a launch's units. Its start stays the same even when the
    // original unit exits before the sandbox it started (T2412).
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
      const group = byApp.get(row.app.id);
      if (!group || group.some(copy => copy.isLaunchUnsure)
        || new Set(group.map(copy => copy.start)).size !== group.length) {
        return row;
      }
      const launches = group.map(copy => ({
        id: copy.start,
        name: copy.name || copy.id,
        startedAt: copy.startedAt,
        cpu: copy.cpu,
        memoryBytes: copy.memory,
      }));
      // A single copy has no child row. Keep its original label here and
      // never show the icon of a replacement installation (T2233).
      const app = group.length === 1 ? {
        id: row.app.id,
        name: launches[0].name,
        icon: group[0].isInstalled === false ? undefined : row.app.icon,
      } : row.app;
      return { ...row, app, launches };
    });
    return { activity: { kind: "value", value: groups }, isSample: false };
  }, [running, copies]);
});
