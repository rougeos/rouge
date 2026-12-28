// The Keep Awake menu: the hour, and each app that asks to keep the computer awake.
import { appWindow, clock } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import type { MenuEntry } from "@rouge-kit/components";
import type { KeepAwakeApp } from "./useKeepAwake.ts";

/** The menu's row of the person's own hour: an app's id has a dot, so none reads as this. */
export const HOUR = "hour";

export function keepAwakeEntries(apps: readonly KeepAwakeApp[], until: number | undefined): MenuEntry[] {
  const onWord = t.string`Awake`;
  return [
    { value: HOUR, label: t`For 1 hour`, icon: clock, isChecked: until !== undefined, isAmongMany: true, onWord },
    ...apps.map(app => ({ value: app.id, label: app.name, icon: appWindow, isChecked: !app.isStopped, isAmongMany: true, onWord })),
  ];
}
