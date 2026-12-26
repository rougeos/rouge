// One of T1604's materials on a whole screen, with a switch for which: two of our windows, another
// maker's with a white page, a menu, the dock, and small, a window without a blur. A window is dragged
// by its bar, and the one pressed comes to the front, so that a dark sidebar can be put over the page.
import { useRef, useState, type FC, type RefObject } from "react";
import { within, type DragEvent, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { Column, Draggable, Row } from "@rouge-kit/components";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { WALLPAPER_CHOICES } from "../materials/tint-switches.ts";
import { WALLPAPERS, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { MATERIAL_CHOICES, choiceOf, materialPaint, opaquePaint, type MaterialId } from "./material-choices.ts";
import { OpaqueWindow } from "./opaqueWindow.tsx";
import { OtherWindow } from "./otherWindow.tsx";
import { RoundDock, dockSize } from "./roundDock.tsx";
import { RoundMenu } from "./roundMenu.tsx";
import { RoundSwitch } from "./roundSwitch.tsx";
import { RoundWindow } from "./roundWindow.tsx";

//
// Constants.
//

export const SCREEN_W = 1440, SCREEN_H = 900;
const MENU_BAR_H = 28;

type WindowId = "other" | "behind" | "front";
const START: Record<WindowId, [number, number]> = { other: [56, 62], behind: [800, 76], front: [360, 250] };
const MATERIALS = MATERIAL_CHOICES.map(({ id, name }) => ({ value: id, label: name }));

//
// Props.
//

interface MaterialScreenProps {
  readonly initialMaterial?: MaterialId;
  readonly initialWallpaper?: WallpaperId;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-4
`;

const Switches = tiwi(Row)`
  gap-4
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

export const MaterialScreen: FC<MaterialScreenProps> = props => {
  const { initialMaterial = "today", initialWallpaper = "warm" } = props;
  const [material, setMaterial] = useState(initialMaterial);
  const [wallpaper, setWallpaper] = useState(initialWallpaper);
  const [places, setPlaces] = useState(START);
  // Back to front: the last is in front, and has the focus.
  const [order, setOrder] = useState<WindowId[]>(["other", "behind", "front"]);
  const bars: Record<WindowId, RefObject<HostNode | null>> = { other: useRef(null), behind: useRef(null), front: useRef(null) };
  const choice = choiceOf(material), paint = materialPaint(choice, wallpaper);
  const [dockW, dockH] = dockSize("regular");

  const drag = (id: WindowId) => (e: DragEvent) => {
    if (e.phase === "down") {
      setOrder(all => [...all.filter(w => w !== id), id]);
      return;
    }
    setPlaces(all => ({ ...all, [id]: e.placed }));
  };

  const windowOf = (id: WindowId) => {
    const isActive = order.at(-1) === id;
    return (
      <Draggable key={id} testID={`material-${id}-place`} place={places[id]} handle={bars[id]} constraints={[within({ y: [MENU_BAR_H, undefined] })]} onDrag={drag(id)}>
        {id === "other"
          ? <OtherWindow width={640} height={430} material={paint} isActive={isActive} barRef={bars[id]} testID="material-other" />
          : <RoundWindow width={id === "front" ? 760 : 560} height={id === "front" ? 450 : 360} sidebarWidth={200} material={paint} isActive={isActive} barRef={bars[id]} testID={`material-${id}`} />}
      </Draggable>
    );
  };

  return (
    <Layout>
      <Switches>
        <RoundSwitch label={t`Material`} options={MATERIALS} value={material} testID="material-screen-choice" onChange={setMaterial} />
        <RoundSwitch label={t`Wallpaper`} options={WALLPAPER_CHOICES} value={wallpaper} testID="material-screen-wallpaper" onChange={setWallpaper} />
      </Switches>
      <Screen style={{ w: SCREEN_W, h: SCREEN_H }}>
        <WallpaperField wallpaper={WALLPAPERS[wallpaper]} w={SCREEN_W} h={SCREEN_H} />
        {order.map(windowOf)}
        <view role="none" style={{ abs: [1010, 372] }}><RoundMenu material={paint} /></view>
        <view role="none" style={{ abs: [1240, 700] }}><OpaqueWindow tone={opaquePaint(choice, wallpaper)} /></view>
        <view role="none" style={{ abs: [(SCREEN_W - dockW) / 2, SCREEN_H - dockH - 8] }}><RoundDock size="regular" material={paint} /></view>
        <MenuBar role="none" style={{ abs: [0, 0], w: SCREEN_W, h: MENU_BAR_H }}>
          <AppName>{order.at(-1) === "other" ? t`Another App` : t`Files`}</AppName>
          {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((name, i) => <MenuTitle key={i}>{name}</MenuTitle>)}
        </MenuBar>
      </Screen>
    </Layout>
  );
};
