// The bar's item for an app with no window in front that is opening, taking long to open, not
// answering, or that quit unexpectedly (T662), until there is a dock: its icon, the state in words,
// and a menu with what can be done. One item however many apps there are; the menu then has a line
// and its actions for each.
import type { FC } from "react";
import { Icon, Menu, Pressable, Row, Text } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { appActionOf, appSays, appStateEntries, type AppAction, type AppInState } from "./app-states.ts";
import { SOURCES } from "./notifications.ts";

//
// Props.
//

interface AppStateSignProps {
  readonly apps: readonly AppInState[];
  /** Previews only: its menu is open. */
  readonly isInitiallyOpen: boolean;
  readonly testID: string;
  readonly onAction: (action: AppAction, id: string) => void;
}

//
// Style.
//

const SignBox = tiwi(Pressable)`
  flex
  flex-row
  items-center
  shrink-0
  h-6
  px-2
  gap-1.5
  rounded-md
  corner-continuous
  text-white/90
  active:bg-white/12
  open:bg-white/12
`;

const Tiles = tiwi(Row)`
  gap-1
`;

// The app's icon at the size of the bar's other icons (the prototype's tiles, notificationCard.tsx).
const Tile = tiwi.view`
  flex
  items-center
  justify-center
  size-4
  rounded-[4px]
  corner-continuous
  text-white

  ${{
    app: {
      messages: "bg-[#3faa5a]",
      calendar: "bg-[#e0772e]",
      files: "bg-[#3b82c4]",
      photos: "bg-[#8a5cc9]",
      mail: "bg-[#2f6fd0]",
      system: "bg-[#6b7280]",
    },
  }}
`;

//
// Component.
//

export const AppStateSign: FC<AppStateSignProps> = props => {
  const { apps, isInitiallyOpen, testID, onAction } = props;
  const count = apps.length;
  const says = count === 1 ? appSays(apps[0].name, apps[0].state) : t`${plural(count, { one: "# app", other: "# apps" })}`;

  return (
    <Menu
      label={says}
      entries={appStateEntries(apps)}
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={
        <SignBox label={says}>
          <Tiles role="none">
            {apps.map(app => (
              <Tile key={app.id} role="none" $app={app.id}><Icon icon={SOURCES[app.id].icon} size={11} stroke={2} /></Tile>
            ))}
          </Tiles>
          <Text $tone="inherit">{says}</Text>
        </SignBox>
      }
      onAction={value => {
        const { action, id } = appActionOf(value);
        onAction(action, id);
      }}
    />
  );
};
