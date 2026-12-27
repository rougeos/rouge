// The bar's item for the apps that do not answer (T662): their icons alone, before the status items,
// and only while one does not answer (the owner, 2026-12-26: "I would only do it when not answering,
// and only the icons, not text"; 2026-12-27: "Two icons side by side, one button with a dropdown with
// sections."). A press opens its menu: a section for each app, with Force Quit.
import type { FC } from "react";
import { Icon, Menu, Pressable, type MenuEntry } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { notAnswering } from "./app-states.ts";
import { SOURCES, type NoticeSource } from "./notifications.ts";

//
// Props.
//

interface StuckAppsItemProps {
  /** By the prototype's names, the app in front first. */
  readonly apps: readonly NoticeSource[];
  /** Previews only: its menu is open. */
  readonly isInitiallyOpen: boolean;
  readonly testID: string;
  readonly onForceQuit: (app: NoticeSource) => void;
}

//
// Style.
//

const ItemBox = tiwi(Pressable)`
  flex
  items-center
  justify-center
  shrink-0
  h-6
  px-1.5
  gap-1.5
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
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
// Entries.
//

/** A section for each app: which one it is, and how to end it. */
function sections(apps: readonly NoticeSource[]): MenuEntry[] {
  return apps.flatMap((app, i): MenuEntry[] => [
    ...(i > 0 ? [{ separator: true } as const] : []),
    { group: notAnswering(SOURCES[app].name) },
    { value: app, label: t`Force Quit`, isDestructive: true },
  ]);
}

//
// Component.
//

export const StuckAppsItem: FC<StuckAppsItemProps> = props => {
  const { apps, isInitiallyOpen, testID, onForceQuit } = props;
  const [first] = apps;
  if (first === undefined) {
    return null;
  }
  const count = apps.length;
  const says = count === 1 ? notAnswering(SOURCES[first].name)
    : t`${plural(count, { one: "# app is not answering", other: "# apps are not answering" })}`;

  return (
    <Menu
      label={says}
      entries={sections(apps)}
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={
        <ItemBox label={says}>
          {apps.map(app => (
            <Tile key={app} role="none" $app={app}><Icon icon={SOURCES[app].icon} size={11} stroke={2} /></Tile>
          ))}
        </ItemBox>
      }
      onAction={value => onForceQuit(value as NoticeSource)}
    />
  );
};
