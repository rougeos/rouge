// The choice as the compositor tells it, with each app's name and icon, and what is said back: the
// controller of the row of apps (kit/docs/app-structure.md).
import { useEffect, useMemo, useState } from "react";
import { controller, surfacesHanded } from "@rouge-kit/react";
import { chooseSwitched, saySwitcherDrawn, watchSwitcher, type SwitcherState } from "@rouge-kit/shell-feed";
import { apps as installedApps, useSystemValue, type AppIconFile } from "@rouge-kit/system";

//
// Types.
//

export interface SwitchItem {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  readonly isStuck: boolean;
  readonly isAsking: boolean;
}

export interface SwitcherController {
  readonly choice: { readonly items: readonly SwitchItem[]; readonly selected: number } | undefined;
  /** To be called with whether the picture of the choice is whole: it is then said to be drawn. */
  readonly drawn: (isWhole: boolean) => () => void;
  readonly pick: (index: number) => void;
}

//
// Controller.
//

export const useSwitcher = controller(function useSwitcher(): SwitcherController {
  const [state, setState] = useState<SwitcherState | undefined>(undefined);
  const installed = useSystemValue(installedApps.names);

  useEffect(() => {
    const { now, stop } = watchSwitcher(setState);
    setState(now);
    return stop;
  }, []);

  const items = useMemo(() => state?.apps.map(({ id, isStuck, isAsking }) => {
    const known = installed.kind === "value" ? installed.value : undefined;
    return { id, name: known?.names.get(id) || id, icon: known?.icons.get(id), isStuck, isAsking };
  }), [state, installed]);

  return {
    choice: state && items ? { items, selected: state.selected } : undefined,
    drawn: isWhole => {
      const number = state?.number;
      let isCurrent = true;
      if (isWhole && number !== undefined) {
        void surfacesHanded().then(({ isHanded }) => {
          if (isHanded && isCurrent) {
            saySwitcherDrawn(number);
          }
        });
      }
      return () => {
        isCurrent = false;
      };
    },
    pick: index => {
      if (state) {
        chooseSwitched(state.number, index);
      }
    },
  };
});
