// The Keep Awake tile (T868, D241): it names the app that keeps the screen on, or says how many do.
// A press stops them and the next allows them again; with no app asking it is the person's own "For
// 1 hour". While an app asks, its menu has that hour and each app, with its check mark.
import type { FC, Ref } from "react";
import type { HostNode } from "@rouge-kit/react";
import { appWindow, clock, coffee } from "@rouge-kit/icons";
import { plural, select, t, type Text } from "@rouge-kit/intl";
import { QuickTile } from "./quickTile.tsx";
import { useKeepAwake, type KeepAwakeApp } from "./useKeepAwake.ts";

//
// Constants.
//

/** The menu's row of the person's own hour: an app's id has a dot, so none reads as this. */
const HOUR = "hour";

//
// Props.
//

interface KeepAwakeTileProps {
  readonly toggleRef: Ref<HostNode>;
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly testID: string;
}

//
// Words.
//

/** The one app's name, or how many there are. */
function namesOf(apps: readonly KeepAwakeApp[]): Text {
  const count = apps.length;
  return count === 1 ? apps[0]!.name : t`${plural(count, { one: "# app", other: "# apps" })}`;
}

function untilWords(until: number): Text {
  const end = new Date(until);
  const hour = end.getHours() % 12 || 12;
  const minute = `${end.getMinutes()}`.padStart(2, "0");
  const half = end.getHours() < 12 ? "am" : "pm";
  return t`Until ${hour}:${minute} ${select(half, { am: "AM", other: "PM" })}`;
}

//
// Component.
//

export const KeepAwakeTile: FC<KeepAwakeTileProps> = props => {
  const { toggleRef, isMenuInitiallyOpen, testID } = props;
  const { apps, until, toggle, setStopped, setHour } = useKeepAwake();
  if (apps === undefined) {
    return null;
  }
  const holding = apps.filter(app => !app.isStopped);
  const asking = namesOf(apps);
  const status = holding.length > 0 ? namesOf(holding) : until !== undefined ? untilWords(until) : t`Off`;
  return (
    <QuickTile
      label={t`Keep Awake`}
      status={status}
      icon={coffee}
      state={holding.length > 0 || until !== undefined ? "on" : "off"}
      menuLabel={apps.length > 0 ? t`Keep Awake Options for ${asking}` : undefined}
      menu={apps.length > 0 ? [
        { value: HOUR, label: t`For 1 hour`, icon: clock, isChecked: until !== undefined },
        ...apps.map(app => ({ value: app.id, label: app.name, icon: appWindow, isChecked: !app.isStopped })),
      ] : undefined}
      isMenuInitiallyOpen={isMenuInitiallyOpen}
      toggleRef={toggleRef}
      isFixedWidth
      testID={testID}
      onToggle={toggle}
      onMenu={value => (value === HOUR ? setHour(until === undefined) : setStopped(value, !apps.find(app => app.id === value)?.isStopped))}
    />
  );
};
