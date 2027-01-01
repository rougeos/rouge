// The choice as the compositor tells it, with each app's name and icon, and what is said back: the
// controller of the row of apps (kit/docs/app-structure.md).
import { useEffect, useMemo, useState } from "react";
import { t, useLocale } from "@rouge-kit/intl";
import { controller, surfacesHanded } from "@rouge-kit/react";
import { useInstalledNames } from "@rouge-kit/shell-app-states/names";
import { chooseSwitched, saySwitcherDrawn, watchSwitcher, type SwitcherState } from "@rouge-kit/shell-feed";
import { switchItems, type SwitchItem } from "./switchItems.ts";

//
// Types.
//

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
  const installed = useInstalledNames();

  useEffect(() => {
    const { now, stop } = watchSwitcher(setState);
    setState(now);
    return stop;
  }, []);

  // (A name for an app that has none is plain text, made again when the person changes the language.)
  const { language } = useLocale();
  const items = useMemo(
    () => state && switchItems(state.apps, installed.kind === "value" ? installed.value : undefined, t`Unnamed App`),
    [state, installed, language],
  );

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
