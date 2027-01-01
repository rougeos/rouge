// The apps that do not answer (T662): the controller of the bar's button for them (stuckAppsItem.tsx) and of
// the gray name and menus of the one in front (appMenus.tsx). How each app is comes from
// @rouge-kit/shell-app-states; the compositor marks one only once somebody asked it, and says of itself when
// it answers again. Nothing here runs on a timer.
import { controller, log } from "@rouge-kit/react";
import { t } from "@rouge-kit/intl";
import { useAppStates, type AppState } from "@rouge-kit/shell-app-states";
import { useInstalledNames } from "@rouge-kit/shell-app-states/names";
import type { AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface StuckApp {
  /** The same as long as the app is there. */
  readonly key: string;
  readonly name: string;
  /** Of an entry of a package that has several (LibreOffice Calc): the package's name. */
  readonly packageName: string | undefined;
  readonly icon: AppIconFile | undefined;
  readonly isInFront: boolean;
}

export interface StuckAppsController {
  /** Those that do not answer, the one in front first. */
  readonly apps: readonly StuckApp[];
  /** Has the app in front asked whether it answers: at a press on its name or its menus. */
  readonly onAskFront: () => void;
  /** Ends it at once; what it had not saved is lost. */
  readonly onForceQuit: (key: string) => void;
}

//
// Controller.
//

export const useStuckApps = controller(function useStuckApps(): StuckAppsController {
  const { states, focused, ask, end } = useAppStates();
  const installed = useInstalledNames();
  const names = installed.kind === "value" ? installed.value : undefined;
  const nameOf = (id: string) => names?.names.get(id) || id;

  const stuckOf = ({ key, appId, of, claimed }: AppState): StuckApp => ({
    key,
    // A program that is no app says of itself what it is: a claim, so it has no icon.
    name: appId === undefined ? (claimed?.appId && nameOf(claimed.appId)) || claimed?.title || t.string`Window` : nameOf(appId),
    packageName: of === undefined ? undefined : nameOf(of),
    icon: appId === undefined ? undefined : names?.icons.get(appId),
    isInFront: key === focused?.key,
  });
  const stuck = states.filter(({ condition }) => condition === "notAnswering").map(stuckOf);

  return {
    apps: [...stuck.filter(app => app.isInFront), ...stuck.filter(app => !app.isInFront)],
    onAskFront: () => {
      if (focused !== undefined) {
        ask(focused);
      }
    },
    onForceQuit: key => {
      const state = states.find(one => one.key === key);
      if (state !== undefined) {
        void end(state).then(isOver => {
          if (!isOver) {
            log("[menu bar] an app goes on after it was ended");
          }
        });
      }
    },
  };
});
