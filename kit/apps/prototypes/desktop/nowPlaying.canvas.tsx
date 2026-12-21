// A "now playing" indicator in the middle of the black bar (T313), for the owner: "with the black
// menu/status bar, let's imagine what a centered 'now playing' indicator could look like" and
// "(Taking inspiration from the overlays too)". The owner chose the item in the bar (A) on
// 2026-12-21, on the desktop with the black bar and the rounded area under it (T133). At the top
// the whole desktop, live: what is playing, the buttons a media key would be, and the pointer
// over the item brings the panel out. The second entry holds each state side by side on a slice of
// the bar's middle, the panel's way out and back in stills; the third, a 1280 pt screen with the
// menus and the status. The tracks, the artists and the artwork are made up.
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { NowPlayingIndicator } from "./nowPlayingIndicator.tsx";
import { NowPlayingTextChangeContext } from "./nowPlayingTitle.tsx";
import {
  NOW_PLAYING_GROW,
  NOW_PLAYING_MOTIONS,
  NOW_PLAYING_OVERLAPS,
  NOW_PLAYING_SPRING_BOUNCES,
  NOW_PLAYING_SPRING_DURATIONS,
  NOW_PLAYING_LONG,
  NOW_PLAYING_RATE,
  NOW_PLAYING_RATES,
  NOW_PLAYING_TRACKS,
  nowPlayingReferenceGrow,
  type NowPlayingGrow,
  type NowPlayingMotion,
  type NowPlayingState,
  type NowPlayingTrack,
} from "./nowPlaying.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Title = "short" | "long";

/** A still: a state, a moment of a change, or a moment of the panel's way out or back. */
interface Still {
  readonly caption: string;
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  readonly hold?: { readonly at: number; readonly isReturning: boolean };
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const SCREEN_H = 900;
const CELL_W = 680;
const NARROW_W = 1280;
const NARROW_H = 110;
/** Where a still's track is, in seconds. */
const ELAPSED = 72;

const [SALT, , FERRY] = NOW_PLAYING_TRACKS;

const RATES = NOW_PLAYING_RATES.map(r => ({ value: String(r), label: `${r} a second` }));
const SPRING_DURATIONS = NOW_PLAYING_SPRING_DURATIONS.map(d => ({ value: String(d), label: `${d / 1000} s` }));
const SPRING_BOUNCES = NOW_PLAYING_SPRING_BOUNCES.map(b => ({ value: String(b), label: b === 0 ? "No bounce" : `Bounce ${b}` }));
const OVERLAPS = NOW_PLAYING_OVERLAPS.map(o => ({ value: String(o), label: `${o * 100}% overlap` }));
const MOTIONS: { value: NowPlayingMotion; label: string }[] = [
  { value: "current", label: "Current" },
  { value: "reference", label: "Reference app's" },
];
type TextChange = "before" | "library" | "interrupt";
const TEXT_CHANGES: { value: TextChange; label: string }[] = [
  { value: "before", label: "As before" },
  { value: "library", label: "CrossFade" },
  { value: "interrupt", label: "CrossFade, at once" },
];
const BLURS = [
  { value: "off", label: "Plain" },
  { value: "on", label: "With blur" },
];

const STATES: { value: NowPlayingState; label: string }[] = [
  { value: "playing", label: "Playing" },
  { value: "paused", label: "Paused" },
  { value: "none", label: "Nothing" },
];

const WIDTHS: { value: string; label: string }[] = [
  { value: "1440", label: "1440 pt" },
  { value: "1280", label: "1280 pt" },
];

const TITLES: { value: Title; label: string }[] = [
  { value: "short", label: "Short title" },
  { value: "long", label: "Long title" },
];

const BAR_STILLS: Still[] = [
  { caption: "Playing", state: "playing", track: SALT },
  { caption: "Paused: the title dimmer, the level flat", state: "paused", track: SALT },
  { caption: "The track changing to another album, a moment of it: the artwork flipping, the text changing with a blur fade", state: "playing", track: FERRY, change: { from: SALT, at: 0.65 } },
  { caption: "A long title: the title and the artist each fade out at the end of their place", state: "playing", track: NOW_PLAYING_LONG },
];

/** The item growing into the panel and back (a spring of 0.3 s), at moments of it. */
const PANEL_STILLS: Still[] = [
  { caption: "The pointer over the item, 30 ms in: the item starts to grow and to fade out with a blur", state: "playing", track: SALT, hold: { at: 0.1, isReturning: false } },
  { caption: "75 ms: half grown, the item fading; the panel's content not in yet", state: "playing", track: SALT, hold: { at: 0.25, isReturning: false } },
  { caption: "150 ms: nearly grown, the item's last and the panel's first over each other", state: "playing", track: SALT, hold: { at: 0.5, isReturning: false } },
  { caption: "At rest, 8 pt under the bar: the artwork, the title and the artist in one size, previous, play or pause, next, and the position with its times 16 pt in, in a smaller size", state: "playing", track: SALT, hold: { at: 1, isReturning: false } },
  { caption: "The pointer gone, 150 ms back: the panel's content leaving as the item comes back", state: "playing", track: SALT, hold: { at: 0.5, isReturning: true } },
  { caption: "Nothing playing: nothing in the middle of the bar", state: "none", track: SALT },
];


const NOTES = [
  "For the owner (T313): what is playing, in the middle of the black bar, as you chose (A): an item like a menu title in the bar's own height, with the artwork small, the title, the artist in the quieter ink, and a tiny live level. The bar keeps its own things: the app's menus at the start, the status, the Control Center and the clock at the end; the item is never wider than what is free in the middle, also at 1280 pt (the third entry). B and C are gone.",
  "Current, after your ninth note: a spring, as the island's motion is (Apple publishes no values for it; its springs are given by a time and a bounce, as ours are): 0.3 s since your twelfth note, with a bounce of 0.15, a guess that overshoots by about 2 pt. It keeps its speed when the pointer turns it around. The item and the panel's content each fade over 0.2 s, half over each other. Its switches try other times, bounces and overlaps.",
  "Reference app's, as you asked: that app's timings for its pill. The shape moves in 300 ms on cubic-bezier(0.22, 0.61, 0.36, 1), drawn as its spring equivalent, 0.3 s with no bounce. Out, the item fades out over 100 ms and the content in over 180 ms from 100 ms; back, 120 ms out and 140 ms in from 100 ms. Plain fades; With blur adds ours.",
  "From your seventh and eighth notes, as the island: the item in the bar grows into the panel, a black shape from a pill around the item (the bar's height, 6 pt each side, after your tenth note) to the panel's place 8 pt under the bar, the item staying inside it; let go, it shrinks back into the item.",
  "Kept from your fifth note: while the panel is out, the bar above it and the 8 pt between the bar and it keep it out too, besides the item and the panel; it goes back 90 ms after the pointer has left them. In the panel, what is in its corners sits on the corners' 22 pt circles: the artwork 14 pt in, next centered on its corner's circle, the times 16 pt in; 320 by 90 pt.",
  "From your third note: the pointer over the item brings the panel out, and a press does the same, for a keyboard or a touch. The panel is tighter: one row with the artwork, the title over the artist and previous, play or pause, next, then the position with the times on either side; the app's name is gone. Its icons are filled (a filled previous was added to the icon set for it).",
  "Kept from the earlier notes: when the track changes, the artwork flips over on its vertical axis, as a card turned over (160 ms each half), only when the artwork changes (Next goes Salt and Cedar, then Tidewater from the same album, then another album), and the text changes with the library's CrossFade (0.3 s, each change starting at once), as you asked; the Title change switch keeps the first version and CrossFade as it ships. A title or an artist too long for its place fades out over its last 16 pt.",
  "The level reads a spectrum, the energy in 26 bands by frequency from bass to treble (thirds of an octave), the shape of what the system will give the shell; each of its three bars shows the loudest of its share of the bands. Until the system gives it, the spectrum is made up from each track's tempo. It is read 20 times a second (a proposal; the switch tries 10, 15, 20 and 30) and each bar moves between readings on a spring with no bounce.",
  "The notch case is its own entry: Desktop: now playing around a notch (compare). The sizes, the inks and the times are proposals.",
];

//
// Props.
//

interface StillProps {
  readonly still: Still;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-start
  gap-6
`;

const Main = tiwi(Column)`
  gap-3
`;

const Notes = tiwi(Column)`
  w-[392px]
  gap-3
`;

const Note = tiwi.text`
  w-[392px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

const ControlLabel = tiwi.text`
  text-xs
  text-secondary
`;

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

const Section = tiwi.text`
  text-sm
  font-semibold
  text-secondary
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[1376px]
  gap-4
`;

const StillBox = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  w-[680px]
  text-xs
  text-secondary
  whitespace-normal
`;

// A slice of the desktop at the middle of its top: the black bar and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  w-[680px]
  h-[132px]
  overflow-hidden
  bg-black
`;

const Wallpaper = tiwi.view`
  absolute
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const NarrowBox = tiwi.view`
  relative
  w-[1280px]
  overflow-hidden
`;

//
// Component.
//

const noop = () => {};

const StillCell: FC<StillProps> = props => {
  const { still } = props;

  return (
    <StillBox role="group" aria-label={still.caption}>
      <Caption>{still.caption}</Caption>
      <Cell role="none">
        <Wallpaper role="none" style={{ abs: [-(1440 - CELL_W) / 2, DESKTOP_BAR.h], w: 1440, h: 872 }} />
        <NowPlayingIndicator
          state={still.state}
          track={still.track}
          elapsed={ELAPSED}
          screenWidth={CELL_W}
          isAnimated={false}
          rate={NOW_PLAYING_RATE}
          grow={NOW_PLAYING_GROW}
          change={still.change}
          hold={still.hold}
          testID={still.hold ? "np-still-held" : "np-still"}
          onPrevious={noop}
          onPlayPause={noop}
          onNext={noop}
        />
      </Cell>
    </StillBox>
  );
};

const Compare: FC = () => {
  const k = useKnobs({
    state: knob<NowPlayingState>("playing", ["playing", "paused", "none"]),
    width: knob<string>("1440", ["1440", "1280"]),
    title: knob<Title>("short", ["short", "long"]),
    rate: knob<string>(String(NOW_PLAYING_RATE), NOW_PLAYING_RATES.map(String)),
    growTime: knob<string>(String(NOW_PLAYING_GROW.duration), NOW_PLAYING_SPRING_DURATIONS.map(String)),
    bounce: knob<string>(String(NOW_PLAYING_GROW.bounce), NOW_PLAYING_SPRING_BOUNCES.map(String)),
    overlap: knob<string>("0.5", NOW_PLAYING_OVERLAPS.map(String)),
    motion: knob<NowPlayingMotion>("current", [...NOW_PLAYING_MOTIONS]),
    textChange: knob<TextChange>("interrupt", ["before", "library", "interrupt"]),
    blur: knob<string>("off", ["off", "on"]),
  });
  // Ours: the one coming in starts to fade in this far into the other's fade.
  const fades = { out: 200, in: 200, inAt: 200 * (1 - Number(k.overlap)) };
  const grow: NowPlayingGrow =
    k.motion === "reference"
      ? nowPlayingReferenceGrow(k.blur === "on")
      : { ...NOW_PLAYING_GROW, duration: Number(k.growTime), bounce: Number(k.bounce), opening: fades, closing: fades };
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const screenW = Number(k.width);
  const track = k.title === "long" ? NOW_PLAYING_LONG : NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  const isLive = !isSnapshot();
  useEffect(() => {
    if (!isLive || k.state !== "playing") return;
    const t = setInterval(() => setElapsed(e => (e + 1) % track.length), 1000);
    return () => clearInterval(t);
  }, [isLive, k.state, track.length]);

  const step = (by: number) => {
    setKnobs({ title: "short" });
    setIndex(i => (i + by + NOW_PLAYING_TRACKS.length) % NOW_PLAYING_TRACKS.length);
    setElapsed(0);
  };
  const playPause = () => setKnobs({ state: k.state === "playing" ? "paused" : "playing" });

  return (
    <Layout>
      <Main>
        <Controls>
          <ControlLabel>Playing</ControlLabel>
          <SegmentedControl label="Playing" options={STATES} value={k.state} size="small" testID="np-state" onChange={v => setKnobs({ state: v })} />
          <Button size="small" testID="np-previous" onPress={() => step(-1)}>Previous</Button>
          <Button size="small" testID="np-play" onPress={playPause}>Play or Pause</Button>
          <Button size="small" testID="np-next" onPress={() => step(1)}>Next</Button>
          <SegmentedControl label="Title" options={TITLES} value={k.title} size="small" testID="np-title" onChange={v => setKnobs({ title: v })} />
          <SegmentedControl label="Screen" options={WIDTHS} value={k.width} size="small" testID="np-width" onChange={v => setKnobs({ width: v })} />
          <SegmentedControl label="Readings a second" options={RATES} value={k.rate} size="small" testID="np-rate" onChange={v => setKnobs({ rate: v })} />
        </Controls>
        <Controls>
          <ControlLabel>Panel</ControlLabel>
          <SegmentedControl label="Motion" options={MOTIONS} value={k.motion} size="small" testID="np-motion" onChange={v => setKnobs({ motion: v })} />
          <SegmentedControl label="Reference's fades" options={BLURS} value={k.blur} size="small" testID="np-motion-blur" onChange={v => setKnobs({ blur: v })} />
          <SegmentedControl label="Title change" options={TEXT_CHANGES} value={k.textChange} size="small" testID="np-text-change" onChange={v => setKnobs({ textChange: v })} />
        </Controls>
        <Controls>
          <ControlLabel>Current</ControlLabel>
          <SegmentedControl label="Panel's spring time" options={SPRING_DURATIONS} value={k.growTime} size="small" testID="np-grow-time" onChange={v => setKnobs({ growTime: v })} />
          <SegmentedControl label="Panel's bounce" options={SPRING_BOUNCES} value={k.bounce} size="small" testID="np-grow-bounce" onChange={v => setKnobs({ bounce: v })} />
          <SegmentedControl label="Cross-fade overlap" options={OVERLAPS} value={k.overlap} size="small" testID="np-grow-overlap" onChange={v => setKnobs({ overlap: v })} />
        </Controls>
        <Screen role="none" style={{ w: screenW, h: SCREEN_H }}>
          <ScreenMask corner="r16" w={screenW} h={SCREEN_H}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: screenW })} testID="np-desktop" />
          </ScreenMask>
          <NowPlayingTextChangeContext.Provider value={k.textChange}>
            <NowPlayingIndicator
              state={k.state}
              track={track}
              elapsed={Math.min(elapsed, track.length)}
              screenWidth={screenW}
              isAnimated={isLive}
              rate={Number(k.rate)}
              grow={grow}
              testID="np-live"
              onPrevious={() => step(-1)}
              onPlayPause={playPause}
              onNext={() => step(1)}
            />
          </NowPlayingTextChangeContext.Provider>
        </Screen>
      </Main>
      <Notes>
        {NOTES.map(n => <Note key={n}>{n}</Note>)}
      </Notes>
    </Layout>
  );
};

const States: FC = () => (
  <Main>
    <Section>Each state, on a slice of the bar's middle</Section>
    <Grid role="none">
      {BAR_STILLS.map(s => <StillCell key={s.caption} still={s} />)}
    </Grid>
    <Section>The panel coming out of the bar and going back, held at moments</Section>
    <Grid role="none">
      {PANEL_STILLS.map(s => <StillCell key={s.caption} still={s} />)}
    </Grid>
  </Main>
);

const Narrow: FC = () => (
  <Main>
    <Section>On a 1280 pt screen, with the menus and the status, a long title playing</Section>
    <NarrowBox role="none" style={{ h: NARROW_H }}>
      <ScreenMask corner="r16" w={NARROW_W} h={800} shownHeight={NARROW_H}>
        <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: NARROW_W })} hasDock={false} hasWindows={false} testID="np-narrow-desktop" />
      </ScreenMask>
      <NowPlayingIndicator
        state="playing"
        track={NOW_PLAYING_LONG}
        elapsed={ELAPSED}
        screenWidth={NARROW_W}
        isAnimated={false}
        rate={NOW_PLAYING_RATE}
        grow={NOW_PLAYING_GROW}
        testID="np-narrow"
        onPrevious={noop}
        onPlayPause={noop}
        onNext={noop}
      />
    </NarrowBox>
  </Main>
);

// It plays by itself (the level moves and the time counts), so the first-frame check leaves it out.
export const NowPlayingCompare = entry("Desktop: now playing in the black bar (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken", db: FIXTURE, now: NOW, moving: true });

export const NowPlayingStates = entry("Desktop: now playing in the black bar, every state (compare)", () => <States />,
  { group: GROUP, size: [1440, 1000], padding: 24, background: "sunken" });

export const NowPlayingNarrow = entry("Desktop: now playing in the black bar, a 1280 pt screen (compare)", () => <Narrow />,
  { group: GROUP, size: [1328, 200], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
