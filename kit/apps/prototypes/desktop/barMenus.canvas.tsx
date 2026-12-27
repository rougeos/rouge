// How the menu bar gives out its room (T606), the owner's design round, third iteration. Settled:
// the bar sits beside a camera housing and is exactly as tall (the owner, 2026-12-26 and
// 2026-12-27). New, from their answer of 2026-12-27: "If we still don't have enough space enough
// when overflowing on the other side, let's have an overflow menu. We also need to design the
// "many" menus case when there's no notch, and its interaction with Now Playing."
// The first entry shows each case at once; in the second one screen works, and a slider makes it
// narrower. The screens, the housing, the apps and the tracks are made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Preview, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { BarScreen, type BarHousing, type BarMenuList } from "./barScreen.tsx";
import { BAR_STEPS, type SystemChange, type SystemReport } from "./bar-center.ts";
import { NOW_PLAYING_TRACKS, type NowPlayingState } from "./nowPlaying.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Wallpaper = "dark" | "light";

interface Case {
  readonly caption: string;
  readonly width: number;
  readonly housing: BarHousing;
  readonly menuList: BarMenuList;
  readonly playback: NowPlayingState;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

const WIDEST = 1480;
const NARROWEST = 840;
const SCREEN = { h: 920, shownH: 520 } as const;
const STRIP_H = 46;
const ELAPSED = 72;

const HOUSINGS: { value: BarHousing; label: string }[] = [
  { value: "none", label: "None" },
  { value: "outlined", label: "Outlined" },
  { value: "seen", label: "As It Is Seen" },
];
const MENU_LISTS: { value: BarMenuList; label: string }[] = [
  { value: "few", label: "A Few" },
  { value: "many", label: "Many" },
];
const PLAYBACKS: { value: NowPlayingState; label: string }[] = [
  { value: "playing", label: "Playing" },
  { value: "paused", label: "Paused" },
  { value: "none", label: "None" },
];
const WALLPAPERS: { value: Wallpaper; label: string }[] = [
  { value: "dark", label: "Dark" },
  { value: "light", label: "Light" },
];

const many = (caption: string, width: number, housing: BarHousing = "none", playback: NowPlayingState = "playing"): Case => ({ caption, width, housing, menuList: "many", playback });

const CASES: readonly Case[] = [
  { caption: "A few menus: the song keeps the middle", width: 1480, housing: "none", menuList: "few", playback: "playing" },
  many("Many menus: the song sits beside the status icons", 1480),
  many("Less room: the artwork and the level alone", 1280),
  many("Less still: Wi-Fi, then sound, then the battery give way to it", 1180),
  many("The same screen, paused: the song gives way, and the icons stay", 1180, "none", "paused"),
  many("Too many menus: the last ones go into one more menu", 1000),
  many("With a housing: the menus go on after it, then the icons give way", 1480, "outlined"),
  many("With a housing, too many menus: the same last menu", 1180, "outlined"),
];

const NOTES: readonly string[] = [
  "No menu moves when a song starts, stops or changes. The song takes the room the menus leave: the middle, then beside the status icons, then as its artwork and level alone.",
  "While a song plays, Wi-Fi, sound and the battery give way before the last of it does; the Control Center has all three. Paused, the song gives way first. The clock always stays.",
  "The volume, Caps Lock and the song's panel come out from under the bar, so they never cover a menu's title.",
];

const noop = () => undefined;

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

const Cell = tiwi(Column)`
  gap-1
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const SliderBox = tiwi.view`
  w-[200px]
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

const Cases: FC = () => (
  <Page>
    {CASES.map(({ caption, width, housing, menuList, playback }, i) => (
      <Cell key={caption}>
        <Label>{`${caption} (${width} points wide)`}</Label>
        <BarScreen
          width={width}
          height={SCREEN.h}
          shownHeight={STRIP_H}
          housing={housing}
          menuList={menuList}
          isLight={false}
          isBarAlone
          openMenu={undefined}
          hold={undefined}
          playback={playback}
          track={NOW_PLAYING_TRACKS[0]}
          elapsed={ELAPSED}
          report={undefined}
          isAnimated={false}
          testID={`bar-case-${i}`}
          onPrevious={noop}
          onPlayPause={noop}
          onNext={noop}
        />
      </Cell>
    ))}
  </Page>
);

const ToTryPage: FC = () => {
  const k = useKnobs({
    width: knob<number>(WIDEST),
    housing: knob<BarHousing>("none", ["none", "outlined", "seen"]),
    menus: knob<BarMenuList>("many", ["few", "many"]),
    playback: knob<NowPlayingState>("playing", ["playing", "paused", "none"]),
    wallpaper: knob<Wallpaper>("dark", ["dark", "light"]),
    // For a picture: this menu open from the start.
    open: knob<string>("", ["", "More Menus"]),
  });
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const [report, setReport] = useState<SystemReport | undefined>(undefined);
  const levels = useRef({ volume: 9, isCapsOn: false });
  const isLive = !isSnapshot();
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  const isPlaying = k.playback === "playing";
  useEffect(() => {
    if (!isLive || !isPlaying) {
      return undefined;
    }
    const t = setInterval(() => setElapsed(e => (e + 1) % track.length), 1000);
    return () => clearInterval(t);
  }, [isLive, isPlaying, track.length]);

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
          <Label>{`Screen, ${k.width} points wide`}</Label>
          <SliderBox role="none">
            <Slider label="Screen width" value={k.width} min={NARROWEST} max={WIDEST} step={20} size="small" testID="bar-width" onChange={v => setKnobs({ width: v })} />
          </SliderBox>
        </Control>
        <Control role="none">
          <Label>Housing</Label>
          <SegmentedControl label="Housing" options={HOUSINGS} value={k.housing} size="small" testID="bar-housing" onChange={v => setKnobs({ housing: v })} />
        </Control>
        <Control role="none">
          <Label>Menus</Label>
          <SegmentedControl label="Menus" options={MENU_LISTS} value={k.menus} size="small" testID="bar-menus" onChange={v => setKnobs({ menus: v })} />
        </Control>
        <Control role="none">
          <Label>Song</Label>
          <SegmentedControl label="Song" options={PLAYBACKS} value={k.playback} size="small" testID="bar-playback" onChange={v => setKnobs({ playback: v })} />
        </Control>
        <Control role="none">
          <Label>Wallpaper</Label>
          <SegmentedControl label="Wallpaper" options={WALLPAPERS} value={k.wallpaper} size="small" testID="bar-wallpaper" onChange={v => setKnobs({ wallpaper: v })} />
        </Control>
        <Control role="none">
          <Button size="small" testID="bar-volume" onPress={raiseVolume}>Volume Up</Button>
          <Button size="small" testID="bar-caps" onPress={pressCapsLock}>Caps Lock</Button>
          <Button size="small" testID="bar-next" onPress={() => step(1)}>Next Song</Button>
        </Control>
      </Controls>
      <BarScreen
        key={`${k.menus}-${k.housing === "none"}-${k.open}`}
        width={k.width}
        height={SCREEN.h}
        shownHeight={SCREEN.shownH}
        housing={k.housing}
        menuList={k.menus}
        isLight={k.wallpaper === "light"}
        isBarAlone={false}
        openMenu={k.open || undefined}
        hold={undefined}
        playback={k.playback}
        track={track}
        elapsed={elapsed}
        report={report}
        isAnimated={isLive}
        testID="bar-desktop"
        onPrevious={() => step(-1)}
        onPlayPause={() => setKnobs({ playback: isPlaying ? "paused" : "playing" })}
        onNext={() => step(1)}
      />
      {NOTES.map(n => <Note key={n}>{n}</Note>)}
    </Page>
  );
};

//
// Entries.
//

export const EachCase = entry("Menu bar: many menus", () => <Preview><Cases /></Preview>,
  { group: GROUP, size: [WIDEST + 48, CASES.length * (STRIP_H + 32) + 48], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

// The level moves by itself, so the first-frame check leaves it out.
export const ToTry = entry("Menu bar: many menus (try)", () => <ToTryPage />,
  { group: GROUP, size: [WIDEST + 48, 690], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });
