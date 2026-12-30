// T2753's desktop: two of our apps' windows (Files and Task Manager, over invented data), a menu and
// the dock, in one of four materials over one of seven wallpapers. A window is dragged by its bar,
// and the one pressed comes to the front.
import { useRef, useState, type FC, type RefObject } from "react";
import { Fakes, within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Draggable, Row, WindowChromeContext } from "@rouge-kit/components";
import { LIST, SampleFiles } from "../../../../apps/files/src/files.canvas.tsx";
import { TaskManager } from "../../../../apps/task-manager/src/taskManager.tsx";
import { RUNNING } from "../../../../apps/task-manager/src/taskManager.canvas.tsx";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { CHOICES, WALLPAPER_CHOICES, plainPaint, tintedPaint, type ChoiceId, type WallpaperChoice } from "./choices.ts";
import { MATCH_WALLPAPERS } from "./match-wallpapers.ts";
import { RoundDock, dockSize } from "./roundDock.tsx";
import { RoundMenu } from "./roundMenu.tsx";
import { RoundSwitch } from "./roundSwitch.tsx";

//
// Constants.
//

export const SCREEN_W = 1280, SCREEN_H = 760;
const MENU_BAR_H = 28;

type WindowId = "files" | "tasks";
const START: Record<WindowId, [number, number]> = { files: [330, 180], tasks: [56, 56] };
const OPTIONS = CHOICES.map(({ id, name }) => ({ value: id, label: name }));

//
// Props.
//

interface MaterialDesktopProps {
  readonly initialChoice?: ChoiceId;
  readonly initialWallpaper?: WallpaperChoice;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
`;

const Switches = tiwi(Row)`
  gap-4
`;

const Figures = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const MenuBar = tiwi(Row)`
  items-center
  gap-4
  px-4
  bg-black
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

//
// Component.
//

export const MaterialDesktop: FC<MaterialDesktopProps> = props => {
  const { initialChoice = "A", initialWallpaper = "default" } = props;
  const [id, setId] = useState(initialChoice);
  const [wallpaper, setWallpaper] = useState(initialWallpaper);
  const [places, setPlaces] = useState(START);
  // Back to front: the last is in front, and has the focus.
  const [order, setOrder] = useState<WindowId[]>(["tasks", "files"]);
  const bars: Record<WindowId, RefObject<HostNode | null>> = { files: useRef(null), tasks: useRef(null) };
  const choice = CHOICES.find(c => c.id === id)!;
  const paint = tintedPaint(choice, wallpaper);
  const [dockW, dockH] = dockSize("regular");

  const drag = (which: WindowId) => (e: DragEvent) => {
    if (e.phase === "down") {
      setOrder(all => [...all.filter(w => w !== which), which]);
      return;
    }
    setPlaces(all => ({ ...all, [which]: e.placed }));
  };

  const windowOf = (which: WindowId) => {
    const isActive = order.at(-1) === which;
    return (
      <Draggable key={which} testID={`again-${which}-place`} place={places[which]} handle={bars[which]} constraints={[within({ y: [MENU_BAR_H, undefined] })]} onDrag={drag(which)}>
        <WindowChromeContext.Provider value={{ material: paint, barRef: bars[which] }}>
          {which === "files"
            ? <SampleFiles initial={LIST} size={[780, 480]} isActive={isActive} />
            : <Fakes fakes={RUNNING}><TaskManager isActive={isActive} testID="taskManager" /></Fakes>}
        </WindowChromeContext.Provider>
      </Draggable>
    );
  };

  return (
    <Layout>
      <Switches>
        <RoundSwitch label={t`Material`} options={OPTIONS} value={id} testID="again-choice" onChange={setId} />
        <RoundSwitch label={t`Wallpaper`} options={WALLPAPER_CHOICES} value={wallpaper} testID="again-wallpaper" onChange={setWallpaper} />
      </Switches>
      <Figures>{choice.figures}</Figures>
      <Screen style={{ w: SCREEN_W, h: SCREEN_H }}>
        <WallpaperField wallpaper={MATCH_WALLPAPERS[wallpaper]} w={SCREEN_W} h={SCREEN_H} />
        {order.map(windowOf)}
        <view role="none" style={{ abs: [1030, 330] }}><RoundMenu material={plainPaint(choice)} /></view>
        <view role="none" style={{ abs: [(SCREEN_W - dockW) / 2, SCREEN_H - dockH - 8] }}><RoundDock size="regular" material={paint} /></view>
        <MenuBar role="none" style={{ abs: [0, 0], w: SCREEN_W, h: MENU_BAR_H }}>
          <AppName>{order.at(-1) === "files" ? t`Files` : t`Task Manager`}</AppName>
          {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((name, i) => <MenuTitle key={i}>{name}</MenuTitle>)}
        </MenuBar>
      </Screen>
    </Layout>
  );
};
