// A whole screen, 1440 by 900, to try the key on (T2208): the black menu bar, the wallpaper, the
// windows of the desktop in sight, and over them the switcher in one of its two looks.
import type { FC } from "react";
import { Row } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { WALLPAPERS } from "../materials/wallpaper-tint.ts";
import { SwitcherList } from "./switcherList.tsx";
import { SwitcherRow } from "./switcherRow.tsx";
import { SwitcherWindow } from "./switcherWindow.tsx";
import type { useSwitcher } from "./useSwitcher.ts";

//
// Types.
//

export type SwitcherLook = "row" | "list";

//
// Constants.
//

export const SCREEN_W = 1440, SCREEN_H = 900;
const BAR_H = 28;
const AREA_H = SCREEN_H - BAR_H;

//
// Props.
//

interface SwitcherDesktopProps {
  readonly switcher: ReturnType<typeof useSwitcher>;
  readonly look: SwitcherLook;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Bar = tiwi(Row)`
  absolute
  items-center
  gap-4
  px-4
`;

const AppName = tiwi.text`
  text-xs
  font-semibold
  text-white/90
`;

const MenuTitle = tiwi.text`
  text-xs
  text-white/90
`;

const Spacer = tiwi.view`
  grow
`;

const Dot = tiwi.view`
  size-1.5
  rounded-full

  ${{
    way: {
      here: "bg-white/90",
      away: "bg-white/35",
    },
  }}
`;

const Clock = tiwi.text`
  text-xs
  text-white/90
  tabular-nums
`;

const Area = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

// Over the windows while the panel is there: a press outside it takes the choice back and reaches
// no app.
const Shield = tiwi.view`
  absolute
  inset-0
`;

const Middle = tiwi.view`
  absolute
  inset-0
  flex
  items-center
  justify-center
`;

//
// Component.
//

export const SwitcherDesktop: FC<SwitcherDesktopProps> = props => {
  const { switcher, look } = props;
  const { apps, items, held } = switcher;
  const front = apps[0];
  const desktop = front?.desktop ?? 0;
  const inSight = apps.filter(a => a.desktop === desktop);
  const hasDesktops = apps.some(a => a.desktop === 1);
  // Behind first: the app used last is drawn last, and in it the window used last.
  const windows = [...inSight].reverse().flatMap(a => [...a.windows].reverse().map(w => ({ window: w, mark: a.mark })));

  return (
    <Screen style={{ w: SCREEN_W, h: SCREEN_H }}>
      <Bar role="none" style={{ abs: [0, 0], w: SCREEN_W, h: BAR_H }}>
        {front ? <AppName>{front.name}</AppName> : null}
        {front ? [t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>) : null}
        <Spacer role="none" />
        {hasDesktops ? [0, 1].map(i => <Dot key={i} role="none" $way={i === desktop ? "here" : "away"} />) : null}
        <Clock>{t`Sun Dec 27  9:41`}</Clock>
      </Bar>
      <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: 16 }}>
        <WallpaperField wallpaper={WALLPAPERS.cold} w={SCREEN_W} h={AREA_H} />
        {windows.map(({ window, mark }, i) => <SwitcherWindow key={window.id} window={window} mark={mark} isActive={i === windows.length - 1} />)}
        {held?.isShown ? (
          <>
            <Shield role="button" aria-label={t`Cancel`} focusable={false} testID="switcher-outside" onPress={switcher.cancel} />
            <Middle role="none">
              {look === "row" ? (
                <SwitcherRow items={items} selected={held.index} screenWidth={SCREEN_W} testID="switcher" onPick={switcher.pick} />
              ) : (
                <SwitcherList items={items} selected={held.index} screenHeight={AREA_H} testID="switcher" onPick={switcher.pick} />
              )}
            </Middle>
          </>
        ) : null}
      </Area>
    </Screen>
  );
};
