// T612's tinted desktop: the Materials desktop's two windows (Files and Messages) over one of six
// wallpapers (wallpaper-tint.ts), their chrome tinted by the wallpaper. Built on the Materials
// desktop (materialsDesktop.tsx): the windows move by their title bars, the one pressed comes to
// the front, and they follow the drag on the interface thread. A panel at the top end holds the
// switches: the wallpaper; where the tint comes from (none, the whole picture's mean colour, or the
// mean of the part under each window, taken again as the window moves); how strong it is; whether
// the content panels take it too; and whether the chrome is the material, over a blur of the
// wallpaper, or opaque, as a window is drawn where the blur is not offered.
//
// The chrome's tint is the frame's own fill (a WindowChromeContext material). The content card is
// the library's and has no tint yet, so here a wash over the card stands in for it (wallpaper-tint.ts,
// `washTones`): it moves the card's text 3% towards its colour too, which a real tint would not.
import { useRef, useState, type FC } from "react";
import type { TrackEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { t } from "@rouge-kit/intl";
import { WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/files.tsx";
import { Messages } from "../messages/messages.tsx";
import { MATERIAL } from "./material.ts";
import { DESKTOP_H, DESKTOP_W, MENU_H, type Place, type WindowId } from "./desktop.ts";
import { WallpaperField } from "./wallpaperField.tsx";
import { TintPanel } from "./tintPanel.tsx";
import { useTintSwitches, type TintChoices } from "./tint-switches.ts";
import { STRENGTH, WALLPAPERS, WASH, chromeStyle, washTones, windowSample, type Rect } from "./wallpaper-tint.ts";

//
// Constants.
//

const PANEL_W = 404;
const START: Record<WindowId, Place> = { files: [32, 56], messages: [372, 300] };
const SIZE: Record<WindowId, [number, number]> = { files: [700, 420], messages: [660, 400] };

// Each window's content card, from the window's top start corner: x, y, width, height and its
// corner. Files: right of its 200 pt sidebar, under its 44 pt bar, 8 pt in from the end and the
// bottom. Messages: right of its 280 pt side pane, 8 pt in from the top, the end and the bottom.
const CARD: Record<WindowId, (w: number, h: number) => Rect> = {
  files: (w, h) => [200, 44, w - 208, h - 52],
  messages: (w, h) => [280, 8, w - 288, h - 16],
};
const CARD_RADIUS = 10;

//
// Props.
//

interface TintDesktopProps {
  /** The switches' first state (INITIAL_TINT for what is left out). */
  readonly initial?: Partial<TintChoices>;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const MenuBar = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
  px-4
  border-b-hairline
  border-line-1
`;

const AppName = tiwi.text`
  text-[13px]
  font-semibold
  text-primary
`;

const MenuTitle = tiwi.text`
  text-[13px]
  text-primary
`;

const Wash = tiwi.view`
  corner-continuous
`;

//
// Component.
//

export const TintDesktop: FC<TintDesktopProps> = props => {
  const { initial } = props;
  const switches = useTintSwitches(initial);
  const { choices } = switches;
  const [places, setPlaces] = useState(START);
  // The places as last set, which a press reads before any render shows them.
  const latest = useRef(START);
  // Back to front: the last is in front, and has the focus.
  const [order, setOrder] = useState<WindowId[]>(["files", "messages"]);
  const grab = useRef<{ id: WindowId; from: Place } | null>(null);

  const track = (id: WindowId) => (e: TrackEvent) => {
    if (e.phase === "down") {
      grab.current = { id, from: latest.current[id] };
      setOrder((o) => [...o.filter((w) => w !== id), id]);
      return;
    }
    const g = grab.current;
    if (!g || g.id !== id) return;
    // The title bar stays below the menu bar, as a window manager keeps it.
    const to: Place = e.canceled ? g.from : [g.from[0] + e.dx, Math.max(MENU_H, g.from[1] + e.dy)];
    latest.current = { ...latest.current, [id]: to };
    setPlaces(latest.current);
    if (e.phase === "up") grab.current = null;
  };

  const wallpaper = WALLPAPERS[choices.wallpaper];
  const k = STRENGTH[choices.strength];
  const sampleOf = (id: WindowId) => windowSample(wallpaper, [DESKTOP_W, DESKTOP_H], choices.source, [...places[id], ...SIZE[id]]);
  const front = order[order.length - 1];

  const win = (id: WindowId) => {
    const s = sampleOf(id);
    const [w, h] = SIZE[id];
    const wash = choices.scope === "content" ? washTones(s, k) : undefined;
    const card = CARD[id](w, h);
    return (
      <view key={id} testID={`tint-${id}-place`} style={{ abs: places[id] }} follow={{ axes: "both", within: { y: [MENU_H, null] } }}>
        <WindowChromeContext.Provider value={{ material: chromeStyle(choices.chrome, s, k), onBarTrack: track(id) }}>
          {id === "files"
            ? <Files width={w} height={h} isActive={front === "files"} testID="tint-files" />
            : <Messages start={4} width={w} height={h} isActive={front === "messages"} testID="tint-messages" />}
        </WindowChromeContext.Provider>
        {wash ? <Wash role="none" style={{ abs: [card[0], card[1]], w: card[2], h: card[3], radius: CARD_RADIUS, fill: wash, opacity: WASH }} /> : null}
      </view>
    );
  };

  return (
    <Screen style={{ w: DESKTOP_W, h: DESKTOP_H }}>
      <WallpaperField wallpaper={wallpaper} w={DESKTOP_W} h={DESKTOP_H} />
      {order.map(win)}
      <MenuBar testID="tint-menubar" style={{ abs: [0, 0], w: DESKTOP_W, h: MENU_H, ...MATERIAL }}>
        <AppName>{front === "files" ? t`Files` : t`Messages`}</AppName>
        {[t`File`, t`Edit`, t`View`, t`Window`, t`Help`].map((m, i) => <MenuTitle key={i}>{m}</MenuTitle>)}
      </MenuBar>
      <view role="none" style={{ abs: [DESKTOP_W - 12 - PANEL_W, MENU_H + 12], w: PANEL_W }}>
        <TintPanel switches={switches} testID="tint-panel" samples={[
          { name: t`Files`, hex: sampleOf("files") },
          { name: t`Messages`, hex: sampleOf("messages") },
        ]} />
      </view>
    </Screen>
  );
};
