// The menus of the app in front at the bar's start (D80, T2369, T2537), as the Desktop prototype's black bar has
// them: a title each, which opens its menu under it. The first is the app's name, in the bar's semibold, and its menu
// is the desktop's own, the same for every app: Hide, Hide Others, Show All and Quit. After it come the app's menus.
// What is in one of those is asked for as it opens. An app without menus has its name's alone, and so has one that
// does not say where they are.
//
// While the app in front does not answer, its name and titles are gray and take no press, and a menu of theirs
// that is open closes: nothing in it could act, and what would be chosen might run much later (T662; the owner,
// 2026-12-26: "We can just gray out the menus or something"). They are back as soon as it answers. A press on the
// name or a title has the app asked.
//
// The name is what the app installed says (useAppName.ts), or the id. An app in a sandbox has the id its sandbox
// gave (T2065). Otherwise both are claims, not facts: a program in no sandbox may set any app id on its window, ours
// included, and any process of the person may install an entry (an id the image names keeps the image's name). So
// nothing is decided from it: the menu acts on the compositor's own word of which window is in front and who has it
// (useAppNameMenu.ts). It is drawn in a text element of its own, a paragraph laid out alone, never a run inside
// another text. The compositor strips control characters and the bidirectional controls from an id (T431), the
// system helper from a name. The app's titles are its own words, each in an element of its own too.
import type { FC } from "react";
import { appMenuEntries, appMenuRowOf, MenuBar, Row, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { menuNote } from "@rouge-kit/shell-controls/menuNote";
import { tiwi } from "@rouge-kit/style";
import { BarItem } from "./barItem.tsx";
import { useAppMenus, type OpenAppMenu } from "./useAppMenus.ts";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu, type AppNameMenuController } from "./useAppNameMenu.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useStuckApps } from "./useStuckApps.ts";

//
// Constants.
//

/** The id of the menu under the app's name: the app's own are numbers. */
const NAME = "name";
/** As many letters of the app's name as a row of its menu shows. */
const NAME_MOST = 32;

//
// Props.
//

interface AppMenusProps {
  /** Previews only: the menu with this title open. */
  readonly initiallyOpen?: string;
  /** The key into the bar over a full screen app (T1639): as MenuBar's `openRequest`. */
  readonly openRequest?: number;
}

//
// Style.
//

// The bar's end keeps its room: these are cut before it.
const Titles = tiwi(Row)`
  items-center
  shrink-0
`;

const Title = tiwi.text`
  text-xs
  truncate

  ${{
    ink: {
      full: `text-white/90`,
      gray: `text-white/35`,
    },
  }}
`;

// Clipped by its box: a name drawn from a pile of combining marks must not draw over its neighbours.
const Name = tiwi(Title)`
  font-semibold
`;

//
// Entries.
//

/** What is in the open menu. Undefined while it is on its way. */
const entriesOf = ({ state, rows }: OpenAppMenu): MenuEntry[] | undefined => {
  switch (state) {
    case "coming":
      return undefined;
    case "late":
      return [menuNote("note", t.string`Loading…`)];
    case "ready": {
      const entries = appMenuEntries(rows);
      return entries.length > 0 ? entries : [menuNote("note", t.string`No Items`)];
    }
    default:
      return [menuNote("note", t.string`Not Answering`)];
  }
};

/** The rows of the menu under the app's name. Command-Q is not shown beside Quit: whether that key quits is the
 *  app's own matter, which the desktop does not know. */
const nameEntriesOf = (full: string, canQuit: boolean): MenuEntry[] => {
  // A menu is as wide as its longest row: a long name is cut.
  const letters = [...full];
  const name = letters.length > NAME_MOST ? `${letters.slice(0, NAME_MOST).join("")}…` : full;
  return [
    { value: "hide", label: t`Hide ${name}`, shortcut: "Meta+H" },
    { value: "hideOthers", label: t`Hide Others`, shortcut: "Alt+Meta+H" },
    { value: "showAll", label: t`Show All` },
    ...(canQuit ? [{ separator: true } as const, { value: "quit", label: t`Quit ${name}` }] : []),
  ];
};

/** What a row of that menu does. */
const nameActionOf = (menu: AppNameMenuController, value: string): (() => void) | undefined =>
  ({ hide: menu.onHide, hideOthers: menu.onHideOthers, showAll: menu.onShowAll, quit: menu.onQuit })[value];

//
// Component.
//

export const AppMenus: FC<AppMenusProps> = props => {
  const { initiallyOpen, openRequest } = props;
  const { app } = useFocusedApp();
  const { name } = useAppName(app?.appId);
  const nameMenu = useAppNameMenu();
  const { id, titles, open, onOpenChange, choose } = useAppMenus();
  const { apps: stuck, onAskFront } = useStuckApps();
  const isStuck = stuck.some(one => one.isInFront);
  const ink = isStuck ? "gray" : "full";

  const onAction = (value: string) => {
    const row = appMenuRowOf(value);
    if (row !== undefined) {
      choose(row);
    } else {
      nameActionOf(nameMenu, value)?.();
    }
  };

  const menus = [
    ...(name === undefined ? [] : [{ id: NAME, title: name, entries: nameEntriesOf(name, nameMenu.canQuit) }]),
    ...titles.filter((title) => title.isMenu && title.title).map((title) => ({
      id: `${title.id}`,
      title: title.title,
      entries: open?.title === title.id ? entriesOf(open) : undefined,
    })),
  ];

  return menus.length === 0 ? undefined : (
    <Titles role="none">
      <MenuBar
        // Of another window: nothing that was open stays so.
        key={`${nameMenu.window}-${id}`}
        menus={menus}
        defaultOpen={initiallyOpen}
        openRequest={openRequest}
        testID="menu-bar-app-menu"
        anchorOf={(key) => `${key}-shape`}
        title={({ id: menu, title }) => (
          <BarItem look="title" label={title}>
            {menu === NAME ? <Name $ink={ink}>{title}</Name> : <Title $ink={ink}>{title}</Title>}
          </BarItem>
        )}
        isDisabled={isStuck}
        onAction={onAction}
        onOpenChange={(menu) => {
          if (menu !== undefined) {
            onAskFront();
          }
          onOpenChange(menu === undefined || menu === NAME ? undefined : Number(menu));
        }}
      />
    </Titles>
  );
};
