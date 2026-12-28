// The item for the icons of apps that have no place in the bar (T2301): how many there are, and a menu
// of them by their apps' names, each with what the icon says of itself: an app may have several. One
// picked there comes into the bar, so that none is out of reach.
import type { FC } from "react";
import { Menu, Pressable } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { AppStatusDot } from "./appStatusDot.tsx";
import type { AppStatusIcon } from "./useAppStatusIcons.ts";

//
// Props.
//

interface AppStatusRestProps {
  readonly icons: readonly AppStatusIcon[];
  /** Previews only: the menu open. */
  readonly isMenuInitiallyOpen?: boolean;
  readonly onPick: (id: number) => void;
}

//
// Style.
//

// The bar's own ink with no tile, as the system's items: it is the bar's, and no app's.
const ItemBox = tiwi(Pressable)`
  relative
  flex
  flex-row
  items-center
  justify-center
  h-[22px]
  px-1
  rounded-md
  corner-continuous
  active:bg-white/12
  open:bg-white/12
`;

const Count = tiwi.text`
  text-xs
  text-white/90
`;

/** So much of an icon's own title is in its row: an app may say more, and a menu is as wide as its widest row. */
const TITLE_CHARACTERS = 40;

const shortened = (title: string): string => {
  const characters = [...title];
  return characters.length <= TITLE_CHARACTERS ? title : `${characters.slice(0, TITLE_CHARACTERS - 1).join("").trimEnd()}…`;
};

//
// Component.
//

export const AppStatusRest: FC<AppStatusRestProps> = props => {
  const { icons, isMenuInitiallyOpen, onPick } = props;
  const wantsAttention = icons.some((icon) => icon.wantsAttention);
  const count = icons.length;
  const label = t`${plural(count, { one: "# more app", other: "# more apps" })}`;

  return (
    <Menu
      label={label}
      entries={icons.map(({ id, name, title }) => ({ value: `${id}`, label: name, detail: title && shortened(title) }))}
      align="end"
      isInitiallyOpen={isMenuInitiallyOpen}
      testID="menu-bar-app-rest"
      trigger={
        <ItemBox label={label} description={wantsAttention ? t`Wants attention` : undefined} testID="menu-bar-app-rest-item">
          <Count>{t`+${count}`}</Count>
          {wantsAttention ? <AppStatusDot /> : undefined}
        </ItemBox>
      }
      onAction={(value) => onPick(Number(value))}
    />
  );
};
