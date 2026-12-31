// A made-up screen's top with the black bar, for the design round on how the bar gives out its room
// (T606, barMenus.canvas.tsx): with a camera housing or without one, of any width, under an app
// with a few menus or many, while something plays. The menus, the now playing item and the overlays
// of a system change are the prototypes' own (Desktop, BarCenter), so what is tried is where they go.
import { useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { MenuBarMenu } from "@rouge-kit/components";
import { BarCenter } from "./barCenter.tsx";
import type { SystemReport } from "./bar-center.ts";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import type { NowPlayingHold } from "./nowPlayingGrowth.tsx";
import type { NowPlayingState, NowPlayingTrack } from "./nowPlaying.ts";
import { barLayoutIn, NOW_PLAYING_SMALL_W, type BarAsked, type BarLayout, type BarWidths, type NowPlayingRoom } from "./barLayout.ts";
import { BarMeasure } from "./barMeasure.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

export type BarHousing = "none" | "outlined" | "seen";
export type BarMenuList = "few" | "many";

/** The words last measured, and the menus they are of. */
interface Measured {
  readonly menuList: BarMenuList;
  readonly widths: BarWidths;
}

/** What the bar was last laid out for, and where the now playing item went. */
interface LaidOut {
  readonly key: string;
  readonly was: NonNullable<BarAsked["was"]>;
  readonly layout: BarLayout;
}

/** Where the now playing item last went. */
interface Went {
  readonly room: NowPlayingRoom;
  readonly wasShown: boolean;
  /** The screen's width then. */
  readonly width: number;
  /** Until then it may still be on its way to another place. */
  readonly travelsUntil: number;
}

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

/** What plays has had no room yet: it is not drawn. */
const NO_ROOM: NowPlayingRoom = { x: 0, w: NOW_PLAYING_SMALL_W, textMax: 0, look: "small", place: "end" };

/** How long the item travels to a new place (Resize's 0.3 s, and its spring's last points). */
const TRAVEL_MS = 450;

/** How many status items the bar has before its clock. */
const STATUS_ITEMS = 3;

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
  const hasHousing = housing !== "none";
  const barHeight = hasHousing ? HOUSING.h : DESKTOP_BAR.h;
  const middle = hasHousing ? { x: (width - HOUSING.w) / 2 - SIDE_W, w: HOUSING.w + 2 * SIDE_W } : undefined;
  const frame = barFrame("r16", "black", { ...DESKTOP_BAR, w: width, h: barHeight })!;
  // The bar is laid out from its words' widths, all in one step. New menus are shown once theirs are
  // known, so the bar goes from the old layout to the new with nothing in between.
  const [measured, setMeasured] = useState<Measured | undefined>(undefined);
  const app = APPS[measured?.menuList ?? menuList];
  const laid = useRef<LaidOut | undefined>(undefined);
  if (measured) {
    // After a change of the width alone, the item takes a roomier place only with room to spare, so
    // that it does not flip about a limit while the screen is narrowed or widened.
    const key = `${measured.menuList} ${playback} ${housing}`;
    const layout = barLayoutIn({
      widths: measured.widths,
      width,
      start: frame.ps - 8,
      end: frame.pe - 8,
      middle,
      isPlaying: playback === "playing",
      statusItems: STATUS_ITEMS,
      was: laid.current?.key === key ? laid.current.was : undefined,
    });
    laid.current = { key, was: layout.song ? (layout.song.look === "small" ? "small" : layout.song.place) : "none", layout };
  }
  const layout = laid.current?.layout;
  // The item's last place: it leaves from there, and comes back without travelling to the new one.
  const last = useRef<Went>({ room: NO_ROOM, wasShown: false, width, travelsUntil: 0 });
  const song = !hasHousing && playback !== "none" ? layout?.song : undefined;
  if (song) {
    const before = last.current;
    const isNewPlace = before.room.place !== song.place || before.room.look !== song.look;
    const travelsUntil = isNewPlace ? Date.now() + TRAVEL_MS : before.travelsUntil;
    // As the screen's width alone changes, the item keeps to the screen's edge as the icons do,
    // unless it is on its way to another place.
    const isFollowing = before.width === width ? before.room.isAtOnce === true && !isNewPlace : Date.now() >= travelsUntil;
    last.current = { room: { ...song, isAtOnce: !before.wasShown || isFollowing }, wasShown: true, width, travelsUntil };
  } else {
    last.current = { ...last.current, wasShown: false, width };
  }

  return (
    <Screen role="none" style={{ w: width, h: shownHeight }}>
      <ScreenMask corner="r16" w={width} h={height} shownHeight={shownHeight}>
        <Desktop
          layout="bar-and-dock"
          barFrame={frame}
          barApp={{ ...app, places: layout }}
          openMenu={openMenu}
          hasWindows={!isBarAlone}
          hasDock={!isBarAlone}
          wallpaper={isLight ? <Light role="none" style={{ w: width, h: height }} /> : undefined}
          testID={testID}
        />
      </ScreenMask>
      <BarCenter
        playback={hasHousing || song ? playback : "none"}
        track={track}
        elapsed={Math.min(elapsed, track.length)}
        report={report}
        screenWidth={width}
        barHeight={barHeight}
        notchWidth={hasHousing ? HOUSING.w : undefined}
        room={hasHousing ? undefined : last.current.room}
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
      <BarMeasure
        name={APPS[menuList].name}
        titles={APPS[menuList].menus.map(m => String(m.title))}
        clock={strings.clockText}
        track={track}
        onMeasure={widths => setMeasured({ menuList, widths })}
      />
      {hasHousing ? (
        <Housing role="none" $outlined={housing === "outlined"} style={{ abs: [(width - HOUSING.w) / 2, 0], w: HOUSING.w, h: HOUSING.h }} />
      ) : null}
    </Screen>
  );
};
