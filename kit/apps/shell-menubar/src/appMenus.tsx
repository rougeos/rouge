// The menus of the app in front, after its name in the bar (D80, T2369), as the Desktop prototype's black bar has
// them: a title each, which opens its menu under it. What is in a menu is asked for as it opens, and its titles
// are the app's own words, each in an element of its own as its name is (focusedAppName.tsx).
//
// An app without menus has none here, and neither has one that does not say where they are: its name stands alone.
import type { FC } from "react";
import { appMenuEntries, appMenuRowOf, MenuBar, Pressable, Row, type MenuEntry } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { menuNote } from "@rouge-kit/shell-controls/menuNote";
import { tiwi } from "@rouge-kit/style";
import { useAppMenus, type OpenAppMenu } from "./useAppMenus.ts";

//
// Props.
//

interface AppMenusProps {
  /** Previews only: the menu with this title open. */
  readonly initiallyOpen?: string;
}

//
// Style.
//

// The app's name gives way before them where the bar is short of room.
const Titles = tiwi(Row)`
  items-center
  shrink-0
`;

const TitleBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  h-6
  px-2
  max-w-[200px]
  overflow-hidden
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
`;

const Title = tiwi.text`
  text-xs
  text-white/90
  truncate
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

//
// Component.
//

export const AppMenus: FC<AppMenusProps> = props => {
  const { initiallyOpen } = props;
  const { id, titles, open, onOpenChange, choose } = useAppMenus();

  const onAction = (value: string) => {
    const row = appMenuRowOf(value);
    if (row !== undefined) {
      choose(row);
    }
  };

  return titles.length === 0 ? undefined : (
    <Titles role="none">
      <MenuBar
        // Of another window: nothing that was open stays so.
        key={id}
        menus={titles.filter((title) => title.isMenu && title.title).map((title) => ({
          id: `${title.id}`,
          title: title.title,
          entries: open?.title === title.id ? entriesOf(open) : undefined,
        }))}
        defaultOpen={initiallyOpen}
        testID="menu-bar-app-menu"
        title={({ title }) => (
          <TitleBox label={title}>
            <Title>{title}</Title>
          </TitleBox>
        )}
        onAction={onAction}
        onOpenChange={(title) => onOpenChange(title === undefined ? undefined : Number(title))}
      />
    </Titles>
  );
};
