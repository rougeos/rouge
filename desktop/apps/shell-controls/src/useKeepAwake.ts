// What keeps the screen on, and stopping it: the Keep Awake tile's controller
// (kit/docs/app-structure.md). The compositor's feed says which apps do and when the person's own
// hour ends (T868, D241), and what is asked of it shows only when it says so: nothing here guesses.
//
// An app's name comes from where the launcher takes it (`apps.names`), never from the app's own
// word; an id with no name there is shown whole.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { askToStayAwake, sayOfAwakeApp, watchAwake, type Awake } from "@rouge-kit/shell-feed";
import { apps as installedApps, useSystemValue, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface KeepAwakeApp {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  /** The person has stopped it: it still asks, and the screen may turn off all the same. */
  readonly isStopped: boolean;
}

export interface KeepAwakeController {
  /** The apps that keep the screen on, or would if not stopped. Undefined where the compositor says
   *  nothing of it: nothing can be shown or done. */
  readonly apps: readonly KeepAwakeApp[] | undefined;
  /** When the person's own hour ends, in milliseconds since 1970. */
  readonly until: number | undefined;
  /** A press on the tile: off what is on, then on again what was stopped, else the person's hour. */
  readonly toggle: () => void;
  readonly setStopped: (id: string, isStopped: boolean) => void;
  readonly setHour: (isOn: boolean) => void;
}

//
// Constants.
//

const HOUR_SECONDS = 3600;

//
// Controller.
//

export const useKeepAwake = controller(function useKeepAwake(): KeepAwakeController {
  const [awake, setAwake] = useState<Awake | undefined>(undefined);
  const installed = useSystemValue(installedApps.names);

  useEffect(() => {
    const watch = watchAwake(setAwake);
    setAwake(watch.now);
    return watch.stop;
  }, []);

  const names = installed.kind === "value" ? installed.value.names : undefined;
  const icons = installed.kind === "value" ? installed.value.icons : undefined;
  const apps = awake?.apps.map(app => ({ ...app, name: names?.get(app.id) || app.id, icon: icons?.get(app.id) }));
  const until = awake?.until;

  const setStopped = (id: string, isStopped: boolean) => sayOfAwakeApp(isStopped ? "stop" : "allow", id);
  const setHour = (isOn: boolean) => askToStayAwake(isOn ? HOUR_SECONDS : 0);
  const toggle = () => {
    const holding = apps?.filter(app => !app.isStopped) ?? [];
    if (holding.length > 0 || until !== undefined) {
      holding.forEach(app => setStopped(app.id, true));
      if (until !== undefined) {
        setHour(false);
      }
    } else if (apps?.length) {
      apps.forEach(app => setStopped(app.id, false));
    } else {
      setHour(true);
    }
  };

  return { apps, until, toggle, setStopped, setHour };
});
