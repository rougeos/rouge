// The live screen of the design round on how the menu bar gives out its room (T606), with its
// controls: the canvas's second entry and the behaviour test (test/bar_room.py) draw the same page.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import { BarScreen, type BarHousing, type BarMenuList } from "./barScreen.tsx";
import { BAR_STEPS, type SystemChange, type SystemReport } from "./bar-center.ts";
import { NOW_PLAYING_TRACKS, type NowPlayingState } from "./nowPlaying.ts";

//
// Types.
//

type Wallpaper = "dark" | "light";

//
// Constants.
//

export const BAR_WIDEST = 1480;
const NARROWEST = 840;
const SCREEN = { h: 920, shownH: 520 } as const;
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

const NOTES: readonly string[] = [
  "No menu moves when a song starts, stops or changes. The song takes the room the menus leave: the middle, then beside the status icons, then as its artwork and level alone.",
  "While a song plays, Wi-Fi, sound and the battery give way before the last of it does; the Control Center has all three. Paused, the song gives way first. The clock always stays.",
  "The volume, Caps Lock and the song's panel come out from under the bar, so they never cover a menu's title.",
];

//
// Props.
//

interface BarTryProps {
  /** The song's time goes on and its level moves; off for a picture. */
  readonly isLive: boolean;
  /** The bar alone over the wallpaper: no windows and no dock, which need the apps' data. */
  readonly isBarAlone: boolean;
}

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

export const BarTry: FC<BarTryProps> = props => {
  const { isLive, isBarAlone } = props;
  const [width, setWidth] = useState<number>(BAR_WIDEST);
  const [housing, setHousing] = useState<BarHousing>("none");
  const [menuList, setMenuList] = useState<BarMenuList>("many");
  const [playback, setPlayback] = useState<NowPlayingState>("playing");
  const [wallpaper, setWallpaper] = useState<Wallpaper>("dark");
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const [report, setReport] = useState<SystemReport | undefined>(undefined);
  const levels = useRef({ volume: 9, isCapsOn: false });
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  const isPlaying = playback === "playing";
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
          <Label>{`Screen, ${width} points wide`}</Label>
          <SliderBox role="none">
            <Slider label="Screen width" value={width} min={NARROWEST} max={BAR_WIDEST} step={20} size="small" testID="bar-width" onChange={setWidth} />
          </SliderBox>
        </Control>
        <Control role="none">
          <Label>Housing</Label>
          <SegmentedControl label="Housing" options={HOUSINGS} value={housing} size="small" testID="bar-housing" onChange={setHousing} />
        </Control>
        <Control role="none">
          <Label>Menus</Label>
          <SegmentedControl label="Menus" options={MENU_LISTS} value={menuList} size="small" testID="bar-menus" onChange={setMenuList} />
        </Control>
        <Control role="none">
          <Label>Song</Label>
          <SegmentedControl label="Song" options={PLAYBACKS} value={playback} size="small" testID="bar-playback" onChange={setPlayback} />
        </Control>
        <Control role="none">
          <Label>Wallpaper</Label>
          <SegmentedControl label="Wallpaper" options={WALLPAPERS} value={wallpaper} size="small" testID="bar-wallpaper" onChange={setWallpaper} />
        </Control>
        <Control role="none">
          <Button size="small" testID="bar-volume" onPress={raiseVolume}>Volume Up</Button>
          <Button size="small" testID="bar-caps" onPress={pressCapsLock}>Caps Lock</Button>
          <Button size="small" testID="bar-next" onPress={() => step(1)}>Next Song</Button>
        </Control>
      </Controls>
      <BarScreen
        key={`${menuList}-${housing === "none"}`}
        width={width}
        height={SCREEN.h}
        shownHeight={SCREEN.shownH}
        housing={housing}
        menuList={menuList}
        isLight={wallpaper === "light"}
        isBarAlone={isBarAlone}
        openMenu={undefined}
        hold={undefined}
        playback={playback}
        track={track}
        elapsed={elapsed}
        report={report}
        isAnimated={isLive}
        testID="bar-desktop"
        onPrevious={() => step(-1)}
        onPlayPause={() => setPlayback(isPlaying ? "paused" : "playing")}
        onNext={() => step(1)}
      />
      {NOTES.map(n => <Note key={n}>{n}</Note>)}
    </Page>
  );
};
