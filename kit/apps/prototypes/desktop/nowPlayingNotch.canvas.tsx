// Now playing around a laptop's notch (T313), after the owner chose A, the item in the bar ("The
// option I like is A, and we can go with this for now, but we'll need a special case for macbooks
// with notches. Can you prototype that case?"). The desktop with the black bar on a 14-inch
// laptop's screen at its usual size, 1512 by 982 pt, with the notch, 200 pt wide, in the middle of
// the bar: live at the top (its top part), then each state side by side under it. The tracks, the artists
// and the artwork are made up.
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { NowPlayingNotch } from "./nowPlayingNotch.tsx";
import { NOW_PLAYING_RATE, NOW_PLAYING_RATES, NOW_PLAYING_TRACKS, type NowPlayingState, type NowPlayingTrack } from "./nowPlaying.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

interface NotchStill {
  readonly caption: string;
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  readonly hold?: { readonly at: number; readonly isReturning: boolean };
  readonly isShowingTitle?: boolean;
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;

/** A 14-inch laptop's screen at its usual size, its notch, and how much of the screen is shown. */
const SCREEN_W = 1512;
const SCREEN_H = 982;
const NOTCH_W = 200;
const SHOWN_H = 330;

const CELL_W = 496;
/** Where a still's track is, in seconds. */
const ELAPSED = 72;

const [SALT, TIDEWATER, FERRY] = NOW_PLAYING_TRACKS;

const RATES = NOW_PLAYING_RATES.map(r => ({ value: String(r), label: `${r} a second` }));

const STATES: { value: NowPlayingState; label: string }[] = [
  { value: "playing", label: "Playing" },
  { value: "paused", label: "Paused" },
  { value: "none", label: "Nothing" },
];

const OUTLINES: { value: string; label: string }[] = [
  { value: "on", label: "Notch outlined" },
  { value: "off", label: "As it is seen" },
];

const ROW_ONE: NotchStill[] = [
  { caption: "Playing: the artwork before the notch, the level after it", state: "playing", track: SALT },
  { caption: "Paused: the level lies flat", state: "paused", track: SALT },
  { caption: "Nothing playing: the notch alone", state: "none", track: SALT },
];

const ROW_TWO: NotchStill[] = [
  { caption: "The track changing to another album, a moment of it: the pill out under the notch, then the old title leaving with a blur as the new one comes in, the artwork flipping", state: "playing", track: FERRY, isShowingTitle: true, change: { from: SALT, at: 0.35 } },
  { caption: "Then for 3 s: the artwork, the new title and artist, and the level, under the notch (here the next song of the same album: no flip)", state: "playing", track: TIDEWATER, isShowingTitle: true },
  { caption: "The pointer over either side: the panel out under the notch with the overlays' liquid motion, here at rest (the artwork and the level have left)", state: "playing", track: SALT, hold: { at: 1, isReturning: false } },
];

const NOTES = [
  "For the owner (T313): A, the item in the bar, on a laptop with a notch, as you asked: \"a dynamic island kind of feel, where we show the art on the left of the notch and the visualizer on the right, and when the song changes it expands for just a little bit under the notch so that we can see the title\". The screen is a 14-inch laptop's at its usual size, 1512 by 982 pt, the notch 200 pt wide in the middle of the bar; the outline shows where it is (switch it off to see it as it is: the notch is as black as the bar).",
  "The artwork sits 10 pt before the notch and the level 10 pt after it: one item that the notch cuts in two, so the title is not in the bar at all.",
  "When the track changes, the black under the notch grows down 26 pt into a pill joined to the bar, holding the artwork, the new title and artist on one line, and the level; after 3 s it goes back up. With the pointer over either side (or a press), the panel comes out under the notch with the overlays' liquid motion, as in the bar.",
  "Changed after your fifth note: on Previous or Next the pill first comes out with the song that was playing, and only once it is nearly out (0.3 s, a proposal) does the artwork flip and the title change with a blur fade. While the panel is out, the bar above it and the space between the bar and it keep it out too, as in the bar; the panel's corners are reworked as in the bar's entry.",
  "Changed after your fourth note: the pill is as wide as what it holds and no wider (12 pt at each end, 10 pt between the artwork, the text and the level), so a short title makes a narrow pill; its size moves on a spring with no bounce. Its inside curves now travel with its sides and fade in and out with it, instead of appearing at their end place. The artwork and the level in the bar no longer travel themselves: they start moving down 8 pt and cross-fade with a blur into the pill's own (0.2 s), and on the way back the pill's fade out as the bar's come back up. The same for the panel: the artwork and the level move down and fade with a blur as it comes out. The panel goes back 90 ms after the pointer has left the notch's sides and the panel (it was 250 ms).",
  "The level is no longer a random stack: it reads a spectrum, the energy in 26 bands by frequency from bass to treble (thirds of an octave), the shape of the data the system will give the shell; its four bars each show the loudest of their share of the bands, bass first. Until the system gives it (a service, passed to the coordinator), the spectrum is made up from the track's tempo: a kick on each beat in the low bands that falls off fast, a bass line, a snare on the off-beat across the middle, voices swelling over four bars, hats on the half-beat at the top. It is read 20 times a second by default (a proposal: the Readings a second switch tries 10, 15, 20 and 30, to find the lowest that still reads in time), and each bar moves between readings on a spring with no bounce as long as the time between them.",
  "Press Next to see the change (Next goes through two songs of one album, then another album). The bar is shown at our 28 pt; a real notch sets the bar's height (taller on these laptops), which is the shell's to measure.",
];

//
// Props.
//

interface StillProps {
  readonly still: NotchStill;
}

//
// Style.
//

const Layout = tiwi(Column)`
  gap-3
`;

const Top = tiwi(Row)`
  items-start
  gap-6
`;

const Notes = tiwi(Column)`
  w-[320px]
  gap-3
`;

const Note = tiwi.text`
  w-[320px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Main = tiwi(Column)`
  gap-3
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

const Strip = tiwi(Row)`
  gap-2
`;

const StillBox = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  w-[496px]
  text-xs
  text-secondary
  whitespace-normal
`;

// A slice of the screen's top at its middle: the bar with the notch and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  w-[496px]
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

//
// Component.
//

const noop = () => {};

const Still: FC<StillProps> = props => {
  const { still } = props;

  return (
    <StillBox role="none">
      <Caption>{still.caption}</Caption>
      <Cell role="none" style={{ h: still.hold ? 136 : 90 }}>
        <Wallpaper role="none" style={{ abs: [-(SCREEN_W - CELL_W) / 2, DESKTOP_BAR.h], w: SCREEN_W, h: SCREEN_H - DESKTOP_BAR.h }} />
        <NowPlayingNotch
          state={still.state}
          track={still.track}
          elapsed={ELAPSED}
          screenWidth={CELL_W}
          notchWidth={NOTCH_W}
          hasOutline
          isAnimated={false}
          rate={NOW_PLAYING_RATE}
          still={{ isShowingTitle: still.isShowingTitle ?? false, change: still.change, hold: still.hold }}
          testID="np-notch-still"
          onPrevious={noop}
          onPlayPause={noop}
          onNext={noop}
        />
      </Cell>
    </StillBox>
  );
};

const Notch: FC = () => {
  const k = useKnobs({
    state: knob<NowPlayingState>("playing", ["playing", "paused", "none"]),
    outline: knob<string>("on", ["on", "off"]),
    rate: knob<string>(String(NOW_PLAYING_RATE), NOW_PLAYING_RATES.map(String)),
  });
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  const isLive = !isSnapshot();
  useEffect(() => {
    if (!isLive || k.state !== "playing") return;
    const t = setInterval(() => setElapsed(e => (e + 1) % track.length), 1000);
    return () => clearInterval(t);
  }, [isLive, k.state, track.length]);

  const step = (by: number) => {
    setIndex(i => (i + by + NOW_PLAYING_TRACKS.length) % NOW_PLAYING_TRACKS.length);
    setElapsed(0);
  };
  const playPause = () => setKnobs({ state: k.state === "playing" ? "paused" : "playing" });

  return (
    <Layout>
      <Top role="none">
        <Main>
          <Controls>
            <ControlLabel>Playing</ControlLabel>
            <SegmentedControl label="Playing" options={STATES} value={k.state} size="small" testID="np-notch-state" onChange={v => setKnobs({ state: v })} />
            <Button size="small" testID="np-notch-previous" onPress={() => step(-1)}>Previous</Button>
            <Button size="small" testID="np-notch-play" onPress={playPause}>Play or Pause</Button>
            <Button size="small" testID="np-notch-next" onPress={() => step(1)}>Next</Button>
            <SegmentedControl label="Notch" options={OUTLINES} value={k.outline} size="small" testID="np-notch-outline" onChange={v => setKnobs({ outline: v })} />
          <SegmentedControl label="Readings a second" options={RATES} value={k.rate} size="small" testID="np-notch-rate" onChange={v => setKnobs({ rate: v })} />
          </Controls>
          <Screen role="none" style={{ w: SCREEN_W, h: SHOWN_H }}>
            <ScreenMask corner="r16" w={SCREEN_W} h={SCREEN_H}>
              <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: SCREEN_W })} hasDock={false} testID="np-notch-desktop" />
            </ScreenMask>
            <NowPlayingNotch
              state={k.state}
              track={track}
              elapsed={Math.min(elapsed, track.length)}
              screenWidth={SCREEN_W}
              notchWidth={NOTCH_W}
              hasOutline={k.outline === "on"}
              isAnimated={isLive}
              rate={Number(k.rate)}
              testID="np-notch"
              onPrevious={() => step(-1)}
              onPlayPause={playPause}
              onNext={() => step(1)}
            />
          </Screen>
          <Strip>
            {ROW_ONE.map(s => <Still key={s.caption} still={s} />)}
          </Strip>
          <Strip>
            {ROW_TWO.map(s => <Still key={s.caption} still={s} />)}
          </Strip>
        </Main>
        <Notes>
          {NOTES.map(n => <Note key={n}>{n}</Note>)}
        </Notes>
      </Top>
    </Layout>
  );
};

export const NowPlayingNotchCompare = entry("Desktop: now playing around a notch (compare)", () => <Notch />,
  { group: GROUP, size: [1904, 1000], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
