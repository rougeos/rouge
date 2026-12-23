import { useMemo } from "react";
import { appWindow, type Icon } from "@rouge-kit/icons";
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue, type SystemValue } from "@rouge-kit/system";

// The desktop supplies labels separately from the running units. Neither the
// presence of an installed entry nor its display name determines membership.
interface AppLabel {
  readonly id: string;
  readonly name: string;
  readonly icon?: Icon;
}

export interface RunningApp {
  readonly app: {
    readonly id: string;
    readonly name: string;
    readonly icon: Icon;
  };
  /** A full core is one. An app can use several. */
  readonly cpu: number | undefined;
  readonly memoryBytes: number | undefined;
}

export interface RunningAppsController {
  readonly activity: SystemValue<readonly RunningApp[]>;
  readonly isSample: boolean;
}

export const useRunningApps = controller(function useRunningApps(
  installed?: SystemValue<readonly AppLabel[]>,
): RunningAppsController {
  const running = useSystemValue(apps.running);
  const labels = useMemo(() => {
    if (installed?.kind !== "value") return undefined;
    return new Map(installed.value.map(app => [app.id, app]));
  }, [installed]);

  // Kit already sums the current account’s units and discards stale baselines.
  // A late name can relabel a current reading, never bring back an exited app.
  return useMemo<RunningAppsController>(() => {
    if (running.kind !== "value") return { activity: running, isSample: false };
    const rows = running.value.map(({ id, cpu, memory }) => {
      const label = labels?.get(id);
      return {
        app: { id, name: label?.name || id, icon: label?.icon ?? appWindow },
        cpu,
        memoryBytes: memory,
      };
    });
    return { activity: { kind: "value", value: rows }, isSample: false };
  }, [running, labels]);
});
