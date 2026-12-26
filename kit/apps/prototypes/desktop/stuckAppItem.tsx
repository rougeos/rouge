// The bar's item for an app that does not answer (T662): its icon alone, before the status items,
// and only while it does not answer (the owner, 2026-12-26: "I would only do it when not answering,
// and only the icons, not text"). A press opens its menu: which app it is, and Force Quit.
import type { FC } from "react";
import { Icon, Menu, Pressable } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { notAnswering } from "./app-states.ts";
import { SOURCES, type NoticeSource } from "./notifications.ts";

//
// Props.
//

interface StuckAppItemProps {
  /** How the prototype names an app and draws its icon. */
  readonly app: NoticeSource;
  /** Previews only: its menu is open. */
  readonly isInitiallyOpen: boolean;
  readonly testID: string;
  readonly onForceQuit: () => void;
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
// Component.
//

export const StuckAppItem: FC<StuckAppItemProps> = props => {
  const { app, isInitiallyOpen, testID, onForceQuit } = props;
  const { name, icon } = SOURCES[app];
  const says = notAnswering(name);

  return (
    <Menu
      label={says}
      entries={[{ group: says }, { value: "quit", label: t`Force Quit`, isDestructive: true }]}
      isInitiallyOpen={isInitiallyOpen}
      testID={testID}
      trigger={
        <ItemBox label={says}>
          <Tile role="none" $app={app}><Icon icon={icon} size={11} stroke={2} /></Tile>
        </ItemBox>
      }
      onAction={onForceQuit}
    />
  );
};
