// The desktop of the docking round (T2905): a whole screen with the black menu bar, a wallpaper,
// three windows from back to front, the place the dragged one will take, and the dock at its settled
// size and place (T780).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { Dock } from "../dock/dock.tsx";
import { APPS, FOLDERS, KEPT } from "../dock/dock-apps.ts";
import { FIRST_CHOICES } from "../dock/dock-choices.ts";
import { AREA_H, BAR_H, METRICS, SCREEN_H, SCREEN_W, SEPARATOR, dockPlace, layoutDock } from "../dock/dock-geometry.ts";
import { useDockDesktop } from "../dock/useDockDesktop.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { halfRect, type Gap, type Side } from "./halves-geometry.ts";
import { HalvesTarget } from "./halvesTarget.tsx";
import { HalvesWindow, type WindowStart } from "./halvesWindow.tsx";

//
// Constants.
//

const AREA_RADIUS = 16;
/** Back to front. */
const WINDOWS: readonly WindowStart[] = [
  { id: "log", kind: "log", title: t`Build Log`, at: [860, 90], size: [460, 300] },
  { id: "files", kind: "files", title: t`Pictures`, at: [180, 330], size: [580, 390] },
  { id: "note", kind: "note", title: t`Trip Notes`, at: [520, 150], size: [520, 420] },
];

//
// Props.
//

interface HalvesDesktopProps {
  readonly gap: Gap;
  readonly delay: number;
  readonly hasWait: boolean;
  readonly wallpaper: WallpaperId;
  readonly appearance: "light" | "dark" | undefined;
  readonly spring: [number, number] | undefined;
  readonly fade: [number, number] | undefined;
  readonly appear: [number, number] | undefined;
  /** A state held for a picture: the windows as they stand, and a half shown. */
  readonly windows?: readonly WindowStart[];
  readonly shownTarget?: Side;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const MenuBar = tiwi(Row)`
  absolute
  items-center
  gap-4
  px-4
`;

const AppName = tiwi.text`
  text-[13px]
  font-semibold
  text-white/90
`;

const MenuTitle = tiwi.text`
  text-[13px]
  text-white/90
`;

const Area = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

const DockLayer = tiwi.view`
  absolute
`;

//
// Component.
//

export const HalvesDesktop: FC<HalvesDesktopProps> = props => {
  const { gap, delay, hasWait, wallpaper, appearance, spring, fade, appear, windows = WINDOWS, shownTarget } = props;
  const [order, setOrder] = useState(() => windows.map(w => w.id));
  const [target, setTarget] = useState<Side | undefined>(shownTarget);
  const dockState = useDockDesktop();
  const m = METRICS.regular;
  const ids = ["apps", `${SEPARATOR}-start`, ...KEPT, `${SEPARATOR}-end`, ...FOLDERS.map(f => `folder-${f.id}`)];
  const layout = layoutDock(ids, m);
  const [dockX, dockY] = dockPlace(layout, m);
  const chosen = WALLPAPERS[wallpaper];
  const chrome = chromeStyle("material", windowSample(chosen, [SCREEN_W, SCREEN_H], "whole", [0, 0, SCREEN_W, SCREEN_H]), STRENGTH.strong);

  const focus = (id: string) => setOrder(o => (o[o.length - 1] === id ? o : [...o.filter(i => i !== id), id]));
  const windowOf = (id: string) => (
    <HalvesWindow key={id} window={windows.find(w => w.id === id)!} gap={gap} delay={delay} hasWait={hasWait} isActive={order[order.length - 1] === id}
      spring={spring} fade={fade} onFocus={focus} onTarget={setTarget} />
  );
  const front = order[order.length - 1]!;

  return (
    <Screen appearance={appearance} role="group" aria-label={t`Screen`} testID="viewport-halves-screen" style={{ w: SCREEN_W, h: SCREEN_H }}>
      <MenuBar role="group" aria-label={t`Menu Bar`} style={{ abs: [0, 0], w: SCREEN_W, h: BAR_H }}>
        <AppName>{APPS.files.name}</AppName>
        {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>)}
      </MenuBar>
      <Area role="none" style={{ abs: [0, BAR_H], w: SCREEN_W, h: AREA_H, radius: AREA_RADIUS }}>
        <WallpaperField wallpaper={chosen} w={SCREEN_W} h={AREA_H} />
        {order.slice(0, -1).map(windowOf)}
        {target ? <HalvesTarget key={target} side={target} rect={halfRect(target, gap)} spring={appear} /> : null}
        {windowOf(front)}
        <DockLayer role="none" style={{ abs: [dockX, dockY], w: layout.width, h: layout.height }}>
          <Dock ids={ids} metrics={m} choices={FIRST_CHOICES} material={chrome} state={dockState} onChange={() => {}} onBusy={() => {}} />
        </DockLayer>
      </Area>
    </Screen>
  );
};
