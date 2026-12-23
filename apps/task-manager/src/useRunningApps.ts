import { useMemo } from "react";
import { appWindow, type Icon } from "@rouge-kit/icons";
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue, type SystemValue } from "@rouge-kit/system";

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

export const useRunningApps = controller(function useRunningApps(): RunningAppsController {
  const running = useSystemValue(apps.running);
  const installed = useSystemValue(apps.names);
  const names = installed.kind === "value" ? installed.value.names : undefined;

  // Kit already sums the current account’s units and discards stale baselines.
  // A late name can relabel a current reading, never bring back an exited app.
  return useMemo<RunningAppsController>(() => {
    if (running.kind !== "value") return { activity: running, isSample: false };
    const rows = running.value.map(({ id, cpu, memory }) => ({
      app: { id, name: names?.get(id) || id, icon: appWindow },
      cpu,
      memoryBytes: memory,
    }));
    return { activity: { kind: "value", value: rows }, isSample: false };
  }, [running, names]);
});
