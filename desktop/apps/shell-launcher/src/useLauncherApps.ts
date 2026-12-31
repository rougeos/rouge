// The apps that the launcher lists, in its order, and starting one: the launcher's controller of the
// apps (kit/docs/app-structure.md).
//
// The panel does not wait for the app it starts. One that does not start is `failed`, and the panel is
// asked for again, to say so. The compositor has it back only if the person did nothing else since; if
// not, it says so the next time it is on the screen. Then no longer.
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { startApp, type StartResult } from "@rouge-kit/apps";
import { useLocale } from "@rouge-kit/intl";
import { controller, log } from "@rouge-kit/react";
import { isSaidInDialog } from "@rouge-kit/shell-app-states/watch";
import { askForLauncher, launcherOpening, watchLauncher } from "@rouge-kit/shell-feed";
import { noteStart } from "./startsUnderWay.ts";
import { apps as installedApps, useSystemValue, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface LauncherApp {
  readonly id: string;
  /** In the session's language, where the app has a name in it. */
  readonly name: string;
  readonly icon: AppIconFile | undefined;
}

interface Failure {
  readonly app: LauncherApp;
  /** The opening of the panel that it was started from. */
  readonly opening: number | undefined;
}

export interface LauncherAppsController {
  /** The system's own first, then by name. Undefined until they are known. */
  readonly apps: readonly LauncherApp[] | undefined;
  /** The app that was started and did not open. */
  readonly failed: LauncherApp | undefined;
  readonly start: (app: LauncherApp) => void;
}

//
// Constants.
//

/** The answers that say it did not open. Of one that gave no answer in time, nobody knows. */
const FAILURES: ReadonlySet<StartResult["kind"]> = new Set(["appMissing", "refused", "startFailed"] as const);

//
// Controller.
//

export const useLauncherApps = controller(function useLauncherApps(): LauncherAppsController {
  const installed = useSystemValue(installedApps.names);
  const { language } = useLocale();
  const [failed, setFailed] = useState<Failure | undefined>(undefined);
  const started = useRef(0);

  const apps = useMemo(() => {
    if (installed.kind !== "value") {
      return undefined;
    }
    const { apps: all, names, icons } = installed.value;
    const { compare } = new Intl.Collator(language, { numeric: true });
    return [...all]
      .filter(([, app]) => !app.isUnlisted)
      .map(([id, app]) => ({ id, name: names.get(id) || id, icon: icons.get(id), isSystem: app.isSystem }))
      .sort((a, b) => Number(b.isSystem) - Number(a.isSystem) || compare(a.name, b.name) || (a.id < b.id ? -1 : 1));
  }, [installed, language]);

  // Said once: it is gone with the panel that showed it. The panel is asked for once it is away: an app
  // can fail before that.
  useEffect(() => {
    if (!failed) {
      return;
    }
    let isSeen = false;
    const { now, stop } = watchLauncher(event => {
      if (event === "opened") {
        isSeen = true;
      } else if (event === "closed" && isSeen) {
        setFailed(undefined);
      } else if (event === "closed") {
        askForLauncher(failed.opening);
      }
    });
    if (now === "closed") {
      askForLauncher(failed.opening);
    }
    return stop;
  }, [failed]);

  const start = useCallback((app: LauncherApp) => {
    started.current += 1;
    const attempt = started.current;
    const opening = launcherOpening();
    setFailed(undefined);
    const asked = startApp(app.id);
    noteStart(app.id, asked);
    const say = () => {
      if (attempt === started.current) {
        setFailed({ app, opening });
      }
    };
    asked.then(
      result => {
        if (result.kind === "startFailed") {
          // One that had started and closed is said in the desktop's dialog (T2794), and not here too.
          void isSaidInDialog(app.id).then(isSaid => { if (!isSaid) say(); });
        } else if (FAILURES.has(result.kind)) {
          say();
        }
      },
      (e: unknown) => {
        log(`[launcher] an app could not be asked to start: ${String(e)}`);
        say();
      },
    );
  }, []);

  return { apps, failed: failed?.app, start };
});
