// The desktop of the docking round (T2905): a whole screen, as large as the room it has, with the black menu bar, a wallpaper,
// three windows from back to front, the place the dragged one will take, and the dock at its settled
// size and place (T780).
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Row } from "@rouge-kit/components";
import { Dock } from "../dock/dock.tsx";
import { APPS, FOLDERS, KEPT } from "../dock/dock-apps.ts";
import { FIRST_CHOICES } from "../dock/dock-choices.ts";
import { BAR_H, METRICS, SEPARATOR, layoutDock } from "../dock/dock-geometry.ts";
import { useDockDesktop } from "../dock/useDockDesktop.ts";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { halfRect, type Gap, type Screen as ScreenSize, type Side } from "./halves-geometry.ts";
import { HalvesTarget } from "./halvesTarget.tsx";
import { HalvesWindow, type WindowStart } from "./halvesWindow.tsx";

//
// Constants.
//

const AREA_RADIUS = 16;
/** Back to front, each at a share of the room, so that they lie apart on any screen. */
export const startingWindows = (screen: ScreenSize): readonly WindowStart[] => [
  { id: "log", kind: "log", title: t`Build Log`, at: [screen.w - 460, 50], size: [400, 260] },
  { id: "files", kind: "files", title: t`Pictures`, at: [screen.w * 0.5, screen.h * 0.36], size: [460, 320] },
  { id: "note", kind: "note", title: t`Trip Notes`, at: [screen.w * 0.12, screen.h * 0.13], size: [440, 360] },
];

//
// Props.
//

interface HalvesDesktopProps {
  readonly screen: ScreenSize;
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
  const { screen, gap, delay, hasWait, wallpaper, appearance, spring, fade, appear, windows = startingWindows(screen), shownTarget } = props;
  const [order, setOrder] = useState(() => windows.map(w => w.id));
  const [target, setTarget] = useState<Side | undefined>(shownTarget);
  const dockState = useDockDesktop();
  const m = METRICS.regular;
  const ids = ["apps", `${SEPARATOR}-start`, ...KEPT, `${SEPARATOR}-end`, ...FOLDERS.map(f => `folder-${f.id}`)];
  const layout = layoutDock(ids, m);
  const areaH = screen.h - BAR_H;
  const [dockX, dockY] = [(screen.w - layout.width) / 2, areaH - m.edge - layout.height];
  const chosen = WALLPAPERS[wallpaper];
  const chrome = chromeStyle("material", windowSample(chosen, [screen.w, screen.h], "whole", [0, 0, screen.w, screen.h]), STRENGTH.strong);

  const focus = (id: string) => setOrder(o => (o[o.length - 1] === id ? o : [...o.filter(i => i !== id), id]));
  const windowOf = (id: string) => (
    <HalvesWindow key={id} window={windows.find(w => w.id === id)!} gap={gap} screen={screen} delay={delay} hasWait={hasWait} isActive={order[order.length - 1] === id}
      spring={spring} fade={fade} onFocus={focus} onTarget={setTarget} />
  );
  const front = order[order.length - 1]!;

  return (
    <Screen appearance={appearance} role="group" aria-label={t`Screen`} testID="viewport-halves-screen" style={{ w: screen.w, h: screen.h }}>
      <MenuBar role="group" aria-label={t`Menu Bar`} style={{ abs: [0, 0], w: screen.w, h: BAR_H }}>
        <AppName>{APPS.files.name}</AppName>
        {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((title, i) => <MenuTitle key={i}>{title}</MenuTitle>)}
      </MenuBar>
      <Area role="none" style={{ abs: [0, BAR_H], w: screen.w, h: areaH, radius: AREA_RADIUS }}>
        <WallpaperField wallpaper={chosen} w={screen.w} h={areaH} />
        {/* One list, so that a window brought forward keeps its state and its press: the target is
            just under the front one. */}
        {[
          ...order.slice(0, -1).map(windowOf),
          target ? <HalvesTarget key={`target-${target}`} side={target} rect={halfRect(target, gap, screen)} spring={appear} /> : null,
          windowOf(front),
        ]}
        <DockLayer role="none" style={{ abs: [dockX, dockY], w: layout.width, h: layout.height }}>
          <Dock ids={ids} metrics={m} choices={FIRST_CHOICES} material={chrome} state={dockState} onChange={() => {}} onBusy={() => {}} />
        </DockLayer>
      </Area>
    </Screen>
  );
};
