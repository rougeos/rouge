// The menus of the window in front, in the bar (T2369; kit/docs/app-structure.md): their titles, what is in the
// one that is open, and what is chosen in it. Whose menus they are, and that nothing chosen in one goes to another
// window, is @rouge-kit/shell-app-menus' to see to.
import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { chooseInAppMenu, openInAppMenu, watchAppMenuBar, type AppMenuBar, type OpenedAppMenu } from "@rouge-kit/shell-app-menus";
import type { AppMenuRow } from "@rouge-kit/system";

//
// Types.
//

/** The menu that a person has open, by the number of its title. */
export interface OpenAppMenu {
  readonly title: number;
  /** `coming`: the app is asked, and a person does not notice yet that it takes time. `late`: a person does. `silent`:
   *  it does not answer. `none`: it has no such menu any more. */
  readonly state: "coming" | "late" | OpenedAppMenu["state"];
  readonly rows: readonly AppMenuRow[];
}

export interface AppMenusController {
  /** Another for each window, and for a window whose menus are others altogether. */
  readonly id: string;
  /** Those of its menus, in their order. */
  readonly titles: readonly AppMenuRow[];
  readonly open: OpenAppMenu | undefined;
  /** Told the number of the title whose menu opens, and undefined as none is open any more. */
  readonly onOpenChange: (title: number | undefined) => void;
  /** A row of the open menu was chosen: it runs in the window whose it is while that is in front, or nowhere. */
  readonly choose: (row: number) => void;
}

//
// Constants.
//

/** So long a person takes for "at once": what is not there by then is said to be on its way. */
const LATE_MS = 100;

const NO_TITLES: readonly AppMenuRow[] = [];

//
// Controller.
//

export const useAppMenus = controller(function useAppMenus(): AppMenusController {
  const [bar, setBar] = useState<AppMenuBar | undefined>(undefined);
  const [open, setOpen] = useState<OpenAppMenu | undefined>(undefined);
  const close = useRef<(() => void) | undefined>(undefined);

  useEffect(() => {
    const watch = watchAppMenuBar(setBar);
    setBar(watch.now);
    return watch.stop;
  }, []);

  const closeMenu = () => {
    close.current?.();
    close.current = undefined;
    setOpen(undefined);
  };

  useEffect(() => closeMenu, []);

  const openMenu = (menu: AppMenuBar["menu"], title: number) => {
    setOpen({ title, state: "coming", rows: [] });
    const late = setTimeout(() => setOpen({ title, state: "late", rows: [] }), LATE_MS);
    const stop = openInAppMenu(menu, title, (read) => {
      clearTimeout(late);
      setOpen({ title, ...read });
    });
    close.current = () => {
      clearTimeout(late);
      stop();
    };
  };

  return {
    id: bar ? `${bar.menu.run}-${bar.menu.binding}` : "none",
    titles: bar?.titles ?? NO_TITLES,
    open,
    onOpenChange: (title) => {
      closeMenu();
      if (bar && title !== undefined) {
        openMenu(bar.menu, title);
      }
    },
    choose: (row) => {
      if (bar) {
        void chooseInAppMenu(bar.menu, row);
      }
    },
  };
});
