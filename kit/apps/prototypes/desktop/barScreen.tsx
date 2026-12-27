// A made-up screen's top with the black bar, for the design round on how the bar gives out its room
// (T606, barMenus.canvas.tsx): with a camera housing or without one, of any width, under an app
// with a few menus or many, while something plays. The menus, the now playing item and the overlays
// of a system change are the prototypes' own (Desktop, BarCenter), so what is tried is where they go.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { MenuBarMenu } from "@rouge-kit/components";
import { BarCenter } from "./barCenter.tsx";
import type { SystemReport } from "./bar-center.ts";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import type { NowPlayingHold } from "./nowPlayingGrowth.tsx";
import type { NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import { NOW_PLAYING_SMALL_W, nowPlayingRoomIn, type NowPlayingRoom } from "./nowPlayingRoom.ts";
import { NowPlayingTextChangeContext } from "./nowPlayingTitle.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import type { BarFree } from "./useBarRoom.ts";

//
// Types.
//

export type BarHousing = "none" | "outlined" | "seen";
export type BarMenuList = "few" | "many";

//
// Constants.
//

/** The housing, made up. */
const HOUSING = { w: 220, h: 34 } as const;

/** What the now playing item takes on each side of the housing (NowPlayingNotch). It is kept free
 *  while nothing plays too, so that no menu moves as a song starts or stops. */
const SIDE_W = 36;

const MANY = ["File", "Edit", "View", "Insert", "Format", "Arrange", "Text", "Shape", "Layer", "Image", "Color", "Filter", "Effect", "Tools", "Window", "Help"];
const FEW = ["File", "Edit", "View", "Window", "Help"];

const menusOf = (titles: readonly string[]): readonly MenuBarMenu[] => titles.map(title => ({
  title,
  entries: ["First Command", "Second Command", "Third Command"].map(label => ({ value: `${title}-${label}`, label })),
}));

/** Made-up apps: one with more menus than most screens have room for beside a housing. */
const APPS: Readonly<Record<BarMenuList, { readonly name: string; readonly menus: readonly MenuBarMenu[] }>> = {
  few: { name: "Notebook", menus: menusOf(FEW) },
  many: { name: "Drawing", menus: menusOf(MANY) },
};

/** What plays has no room: it is not drawn. */
const NO_ROOM: NowPlayingRoom = { x: 0, w: 0, align: "end", look: "small" };

const noop = () => undefined;

//
// Props.
//

interface BarScreenProps {
  readonly width: number;
  /** The screen's height, and how much of it is shown from its top. */
  readonly height: number;
  readonly shownHeight: number;
  readonly housing: BarHousing;
  readonly menuList: BarMenuList;
  readonly isLight: boolean;
  /** The bar alone over the wallpaper: no windows and no dock. */
  readonly isBarAlone: boolean;
  /** Previews only: this menu, by its title, is open. */
  readonly openMenu: string | undefined;
  /** Previews only: a moment of the panel or of an overlay, held still. */
  readonly hold: NowPlayingHold | undefined;
  readonly playback: NowPlayingState;
  readonly track: NowPlayingTrack;
  /** How far into the track, in seconds. */
  readonly elapsed: number;
  readonly report: SystemReport | undefined;
  readonly isAnimated: boolean;
  readonly testID: string;
  readonly onPrevious: () => void;
  readonly onPlayPause: () => void;
  readonly onNext: () => void;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Light = tiwi.view`
  bg-linear-to-br
  from-[#dce6f0]
  via-[#ece3ef]
  to-[#f4e6d6]
`;

// The housing covers whatever passes under it, as a real one does.
const Housing = tiwi.view`
  absolute
  bg-black
  rounded-b-[10px]
  corner-continuous

  ${{
    outlined: `
      border-x
      border-b
      border-white/30
    `,
  }}
`;

//
// Component.
//

export const BarScreen: FC<BarScreenProps> = props => {
  const {
    width, height, shownHeight, housing, menuList, isLight, isBarAlone, openMenu, hold, playback, track, elapsed, report, isAnimated, testID,
    onPrevious, onPlayPause, onNext,
  } = props;
  const [free, setFree] = useState<BarFree | undefined>(undefined);
  const hasHousing = housing !== "none";
  const barHeight = hasHousing ? HOUSING.h : DESKTOP_BAR.h;
  const middle = hasHousing ? { x: (width - HOUSING.w) / 2 - SIDE_W, w: HOUSING.w + 2 * SIDE_W } : undefined;
  const room = !hasHousing && free ? nowPlayingRoomIn(free, width) : undefined;
  const kept = !hasHousing && playback === "playing" ? NOW_PLAYING_SMALL_W : 0;

  return (
    <Screen role="none" style={{ w: width, h: shownHeight }}>
      <ScreenMask corner="r16" w={width} h={height} shownHeight={shownHeight}>
        <Desktop
          layout="bar-and-dock"
          barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: width, h: barHeight })}
          barApp={{ ...APPS[menuList], room: { middle, kept, onFree: setFree } }}
          openMenu={openMenu}
          hasWindows={!isBarAlone}
          hasDock={!isBarAlone}
          wallpaper={isLight ? <Light role="none" style={{ w: width, h: height }} /> : undefined}
          testID={testID}
        />
      </ScreenMask>
      <NowPlayingTextChangeContext.Provider value="separate">
        <BarCenter
          playback={hasHousing || room ? playback : "none"}
          track={track}
          elapsed={Math.min(elapsed, track.length)}
          report={report}
          screenWidth={width}
          barHeight={barHeight}
          notchWidth={hasHousing ? HOUSING.w : undefined}
          room={hasHousing ? undefined : room ?? NO_ROOM}
          hasOutline={false}
          whilePanel="inPanel"
          isReduced={false}
          isPanelHeld={false}
          isAnimated={isAnimated}
          still={hold ? { hold, crossFrom: undefined } : undefined}
          testID={`${testID}-center`}
          onHoldsChange={noop}
          onPrevious={onPrevious}
          onPlayPause={onPlayPause}
          onNext={onNext}
        />
      </NowPlayingTextChangeContext.Provider>
      {hasHousing ? (
        <Housing role="none" $outlined={housing === "outlined"} style={{ abs: [(width - HOUSING.w) / 2, 0], w: HOUSING.w, h: HOUSING.h }} />
      ) : null}
    </Screen>
  );
};
