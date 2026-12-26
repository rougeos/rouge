// How the menu bar sits with a camera housing (T606), for the owner's design round: the bar beside
// the housing and exactly as tall (the owner, 2026-12-26: "Let's align the height of the menu bar
// exactly to the notch height."), or the bar below it, with black on both sides of the housing.
// The switch changes one desktop in place. The menus, the now playing item and the overlays of a
// system change are the prototypes' own (Desktop, BarCenter), so what is tried here is where they
// go. The screen, the housing, the app with many menus and the tracks are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { BarCenter } from "./barCenter.tsx";
import { BAR_STEPS, type SystemChange, type SystemReport } from "./bar-center.ts";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import type { AppMenu } from "./menus.ts";
import { NOW_PLAYING_TRACKS } from "./nowPlaying.ts";
import { NowPlayingTextChangeContext } from "./nowPlayingTitle.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Place = "beside" | "below";
type Wallpaper = "dark" | "light";
type MenuList = "short" | "long";

//
// Constants.
//

const TITLE = "Menu bar: with a camera housing (try)";
const FIXTURE = `${FILES}\n${MESSAGES}`;

/** The made-up screen, how much of it is shown from its top, and its housing. */
const SCREEN = { w: 1480, h: 920, shownH: 520 } as const;
const HOUSING = { w: 220, h: 34 } as const;

/** What the now playing item takes on each side of the housing (NowPlayingNotch). It is kept free
 *  while nothing plays too, so that no menu moves as a song starts or stops. */
const SIDE_W = 36;

const BAR_MIDDLE = { x: (SCREEN.w - HOUSING.w) / 2 - SIDE_W, w: HOUSING.w + 2 * SIDE_W };

const ELAPSED = 72;

const PLACES: { value: Place; label: string }[] = [
  { value: "beside", label: "Beside the Housing" },
  { value: "below", label: "Below It" },
];
const WALLPAPERS: { value: Wallpaper; label: string }[] = [
  { value: "dark", label: "Dark" },
  { value: "light", label: "Light" },
];
const MENU_LISTS: { value: MenuList; label: string }[] = [
  { value: "short", label: "A Few" },
  { value: "long", label: "Many" },
];
const OUTLINES = [
  { value: "on", label: "Outlined" },
  { value: "off", label: "As It Is Seen" },
];

/** An app with more menus than fit before the housing. */
const LONG_TITLES = ["File", "Edit", "View", "Insert", "Format", "Arrange", "Text", "Shape", "Layer", "Image", "Color", "Filter", "Effect", "Tools", "Window", "Help"];
const LONG_APP: { name: string; menus: AppMenu[] } = {
  name: "Drawing",
  menus: LONG_TITLES.map(title => ({
    title,
    entries: ["First Command", "Second Command", "Third Command"].map(label => ({ value: `${title}-${label}`, label })),
  })),
};

const NOTES: readonly string[] = [
  "Beside the housing (my pick): the bar is exactly as tall as the housing, its text the same size, and windows get the whole screen under it. Below it: the screen stays black beside the housing, the bar comes under it, and windows lose the bar's height.",
  "Many menus: those that do not fit go on after the housing. If they need more room, Wi-Fi gives way first, then sound, then the battery; the clock stays.",
  "The volume and Caps Lock come out from under the housing. The now playing item sits around it, as you settled; with many menus and the bar below, it gives way to them.",
];

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Control = tiwi(Row)`
  items-center
  gap-2
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Strip = tiwi.view`
  shrink-0
  bg-black
`;

const Rest = tiwi.view`
  absolute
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

const Note = tiwi.text`
  w-[1480px]
  text-xs
  text-tertiary
  whitespace-normal
`;

//
// Component.
//

const noop = () => {};

const BarWithHousing: FC = () => {
  const k = useKnobs({
    place: knob<Place>("beside", ["beside", "below"]),
    menus: knob<MenuList>("short", ["short", "long"]),
    wallpaper: knob<Wallpaper>("dark", ["dark", "light"]),
    outline: knob<string>("on", ["on", "off"]),
  });
  const [index, setIndex] = useState(0);
  const [isPlaying, setPlaying] = useState(true);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const [report, setReport] = useState<SystemReport | undefined>(undefined);
  const levels = useRef({ volume: 9, isCapsOn: false });
  const isLive = !isSnapshot();
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  useEffect(() => {
    if (!isLive || !isPlaying) {
      return undefined;
    }
    const t = setInterval(() => setElapsed(e => (e + 1) % track.length), 1000);
    return () => clearInterval(t);
  }, [isLive, isPlaying, track.length]);

  const isBeside = k.place === "beside";
  const isLong = k.menus === "long";
  const barHeight = isBeside ? HOUSING.h : DESKTOP_BAR.h;
  const top = isBeside ? 0 : HOUSING.h;
  const isItemShown = isBeside || !isLong;

  const send = (change: SystemChange) => setReport(r => ({ serial: (r?.serial ?? 0) + 1, change }));
  const raiseVolume = () => {
    const l = levels.current;
    l.volume = l.volume >= BAR_STEPS ? 1 : l.volume + 1;
    send({ kind: "volume", level: l.volume / BAR_STEPS, isMuted: false });
  };
  const pressCapsLock = () => {
    const l = levels.current;
    l.isCapsOn = !l.isCapsOn;
    send({ kind: "capsLock", isOn: l.isCapsOn });
  };
  const step = (by: number) => {
    setIndex(i => (i + by + NOW_PLAYING_TRACKS.length) % NOW_PLAYING_TRACKS.length);
    setElapsed(0);
  };

  return (
    <Page>
      <Controls role="none">
        <Control role="none">
          <Label>Menu bar</Label>
          <SegmentedControl label="Menu bar" options={PLACES} value={k.place} testID="housing-place" onChange={v => setKnobs({ place: v })} />
        </Control>
        <Control role="none">
          <Label>Menus</Label>
          <SegmentedControl label="Menus" options={MENU_LISTS} value={k.menus} size="small" testID="housing-menus" onChange={v => setKnobs({ menus: v })} />
        </Control>
        <Control role="none">
          <Label>Wallpaper</Label>
          <SegmentedControl label="Wallpaper" options={WALLPAPERS} value={k.wallpaper} size="small" testID="housing-wallpaper" onChange={v => setKnobs({ wallpaper: v })} />
        </Control>
        <Control role="none">
          <Label>Housing</Label>
          <SegmentedControl label="Housing" options={OUTLINES} value={k.outline} size="small" testID="housing-outline" onChange={v => setKnobs({ outline: v })} />
        </Control>
        <Control role="none">
          <Button size="small" testID="housing-volume" onPress={raiseVolume}>Volume Up</Button>
          <Button size="small" testID="housing-caps" onPress={pressCapsLock}>Caps Lock</Button>
          <Button size="small" testID="housing-next" onPress={() => step(1)}>Next Song</Button>
        </Control>
      </Controls>
      <Screen role="none" style={{ w: SCREEN.w, h: SCREEN.shownH }}>
        <ScreenMask corner="r16" w={SCREEN.w} h={SCREEN.h} shownHeight={SCREEN.shownH}>
          <Strip role="none" style={{ h: top }} />
          <Rest role="none" style={{ abs: [0, top], w: SCREEN.w, h: SCREEN.h - top }}>
            <Desktop
              layout="bar-and-dock"
              barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: SCREEN.w, h: barHeight })}
              barMiddle={isBeside ? BAR_MIDDLE : undefined}
              barApp={isLong ? LONG_APP : undefined}
              wallpaper={k.wallpaper === "light" ? <Light role="none" style={{ w: SCREEN.w, h: SCREEN.h - top }} /> : undefined}
              testID="housing-desktop"
            />
          </Rest>
        </ScreenMask>
        <Rest role="none" style={{ abs: [0, top] }}>
          <NowPlayingTextChangeContext.Provider value="separate">
            <BarCenter
              playback={!isItemShown ? "none" : isPlaying ? "playing" : "paused"}
              track={track}
              elapsed={Math.min(elapsed, track.length)}
              report={report}
              screenWidth={SCREEN.w}
              barHeight={barHeight}
              notchWidth={isBeside ? HOUSING.w : undefined}
              hasOutline={false}
              whilePanel="inPanel"
              isReduced={false}
              isPanelHeld={false}
              isAnimated={isLive}
              still={undefined}
              testID="housing-center"
              onHoldsChange={noop}
              onPrevious={() => step(-1)}
              onPlayPause={() => setPlaying(p => !p)}
              onNext={() => step(1)}
            />
          </NowPlayingTextChangeContext.Provider>
        </Rest>
        <Housing role="none" $outlined={k.outline === "on"} style={{ abs: [(SCREEN.w - HOUSING.w) / 2, 0], w: HOUSING.w, h: HOUSING.h }} />
      </Screen>
      {NOTES.map(n => <Note key={n}>{n}</Note>)}
    </Page>
  );
};

// The level beside the housing moves by itself, so the first-frame check leaves it out.
export const MenuBarHousing = entry(TITLE, () => <BarWithHousing />,
  { group: "Prototypes/Desktop", size: [1528, 700], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });
