// A "now playing" indicator in the middle of the black bar (T313), for the owner: "with the black
// menu/status bar, let's imagine what a centered 'now playing' indicator could look like" and
// "(Taking inspiration from the overlays too)". Three candidates (nowPlaying.ts) on the desktop
// with the black bar and the rounded area under it (T133). At the top the whole desktop, live: a
// switch for the candidate, what is playing, the buttons a media key would be, and a press on the
// indicator opens its panel. The second entry has each candidate in each state, side by side, on a slice of
// the bar's middle; the third each on a 1280 pt screen with the menus and the status. The tracks, the
// artists and the artwork are made up.
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl } from "@rouge-kit/components";
import { Desktop } from "./desktop.tsx";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { barFrame } from "./screen-corners.ts";
import { ScreenMask } from "./screenMask.tsx";
import { NowPlayingIndicator } from "./nowPlayingIndicator.tsx";
import { NOW_PLAYING_LONG, NOW_PLAYING_RATE, NOW_PLAYING_RATES, NOW_PLAYING_TRACKS, type NowPlayingCandidate, type NowPlayingState, type NowPlayingTrack } from "./nowPlaying.ts";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";

//
// Types.
//

type Title = "short" | "long";

/** A row of the stills: a state of every candidate. */
interface StillRow {
  readonly caption: string;
  readonly state: NowPlayingState;
  readonly track: NowPlayingTrack;
  readonly isOpen?: boolean;
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  readonly h: number;
}

//
// Constants.
//

const GROUP = "Prototypes/Desktop";
const FIXTURE = `${FILES}\n${MESSAGES}`;
const SCREEN_H = 900;
const CELL_W = 460;
const NARROW_W = 1280;
const NARROW_H = 110;
/** Where a still's track is, in seconds. */
const ELAPSED = 72;

const [SALT, , FERRY] = NOW_PLAYING_TRACKS;

const RATES = NOW_PLAYING_RATES.map(r => ({ value: String(r), label: `${r} a second` }));

const CANDIDATES: { value: NowPlayingCandidate; label: string }[] = [
  { value: "bar", label: "A. In the bar" },
  { value: "tab", label: "B. A tab from the bar" },
  { value: "line", label: "C. A line on the edge" },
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

const ROWS: StillRow[] = [
  { caption: "Playing", state: "playing", track: SALT, h: 72 },
  { caption: "Paused", state: "paused", track: SALT, h: 72 },
  { caption: "The track changing, a moment of it (the artwork flipping over, the old text leaving and the new one coming in, each with a blur fade)", state: "playing", track: FERRY, change: { from: SALT, at: 0.65 }, h: 72 },
  { caption: "Nothing playing: nothing in the middle of the bar", state: "none", track: SALT, h: 72 },
  { caption: "A long title: the title and the artist each fade out at the end of their place", state: "playing", track: NOW_PLAYING_LONG, h: 72 },
  { caption: "Pressed: the panel, with the artwork, the title, the artist, the position, previous, play or pause, next", state: "playing", track: SALT, isOpen: true, h: 250 },
];

const NOTES = [
  "For the owner (T313): your idea of a \"now playing\" indicator in the middle of the black bar, taking from the overlay that comes out of the bar. Three candidates, each live on this desktop (the switch at the top); the two entries after this one hold every state side by side, and each on a 1280 pt screen. The bar keeps its own things: the app's menus at the start, the status, the Control Center and the clock at the end; the indicator sits in the middle and is never wider than what is free there, also at 1280 pt.",
  "A. In the bar: an item like a menu title, in the bar's own height: the artwork small, the title, the artist in the quieter ink, and a tiny live level (three bars). Borrows from a menu bar's status items; differs by sitting in the middle and saying what plays without a press. Pressed, a black panel drops from the bar, joined to it by inside curves, as the bay of the notifications.",
  "B. A tab from the bar: the black of the bar comes down in the middle as a tab 12 pt deeper, with the artwork, the title and the level, and the position as a thin line along its lower edge. Borrows from the phones' live activity in the display's cut-out and from the overlay's pill (one material with the bar); differs because there is no cut-out to hide and there is a pointer: it narrows to the artwork and a pause glyph when paused, goes back into the bar when nothing plays, and grows into the panel when pressed, on a spring with no bounce.",
  "C. A line on the edge: the quietest. The title alone in the bar, dimmer when paused, and the position as a 2 pt line along the bar's lower edge, in the artwork's color. Borrows from a progress bar; differs by using the edge between the black and the desktop as its place. Pressed, a black pill drops 8 pt under the bar, apart from it, as the volume overlay.",
  "Changed after your note of December 21 (A is \"not bad\"): when the track changes, the artwork flips over on its vertical axis, as a card turned over (the old one turns away to its edge in 160 ms, the new one turns in from the other edge in 160 ms, drawn with perspective), and the text changes with a blur fade in place, the new title and artist coming in as the old ones leave (0.3 s), with no travel. A title or an artist too long for its place fades out over its last 16 pt instead of ending in an ellipsis; the title takes up to 62% of the item's width and the artist the rest. These apply to all three candidates, since they share the artwork and the text. Press Next to see the flip and the blur fade; the long title is in the second entry and behind the Long title switch.",
  "Changed after your second note (A for now): the switch starts on A. The artwork flips only when the artwork changes; the next song of the same album keeps it still (Next goes Salt and Cedar, then Tidewater from the same album, then another album). The level is no longer a random stack: it reads a spectrum, the energy in 26 bands by frequency from bass to treble (thirds of an octave), the shape of what the system will give the shell; each bar shows the loudest of its share of the bands. Until the system gives it, the spectrum is made up from each track's tempo: a kick on each beat in the low bands that falls off fast, a bass line, a snare on the off-beat across the middle, voices swelling over four bars, hats on the half-beat at the top. It is read 20 times a second by default (a proposal; the Readings a second switch tries 10, 15, 20 and 30) and each bar moves between readings on a spring with no bounce as long as the time between them. The notch case is its own entry: Desktop: now playing around a notch (compare).",
  "Motion, where motion is the point: the indicator comes and goes with a blur fade; the track change as above; the tab's size moves on a spring with no bounce (0.5 s). Nothing changes on hover. The panel's controls work: previous, play or pause, next. A press on the indicator again closes the panel.",
  "Rough on purpose, to choose a direction: the sizes, the inks and the times are first guesses. The inside curves where a shape meets the bar are circles for now; the overlay's liquid shape (continuous curves, the neck) can draw them once a direction is chosen.",
];

//
// Props.
//

interface StillProps {
  readonly candidate: NowPlayingCandidate;
  readonly row: StillRow;
}

interface NarrowProps {
  readonly candidate: NowPlayingCandidate;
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
  pt-3
  text-sm
  font-semibold
  text-secondary
`;

const Block = tiwi(Column)`
  gap-1.5
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Strip = tiwi(Row)`
  gap-2
`;

const Head = tiwi.text`
  w-[460px]
  text-xs
  font-semibold
  text-secondary
`;

// A slice of the desktop at the middle of its top: the black bar and, under it, the top of the
// rounded area and its wallpaper (the desktop's own gradient, as it falls there).
const Cell = tiwi.view`
  relative
  w-[460px]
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

const Still: FC<StillProps> = props => {
  const { candidate, row } = props;

  return (
    <Cell role="none" style={{ h: row.h }}>
      <Wallpaper role="none" style={{ abs: [-(1440 - CELL_W) / 2, DESKTOP_BAR.h], w: 1440, h: 872 }} />
      <NowPlayingIndicator
        candidate={candidate}
        state={row.state}
        track={row.track}
        elapsed={ELAPSED}
        isOpen={row.isOpen ?? false}
        screenWidth={CELL_W}
        isAnimated={false}
        rate={NOW_PLAYING_RATE}
        change={row.change}
        testID={`np-still-${candidate}`}
        onToggle={noop}
        onPrevious={noop}
        onPlayPause={noop}
        onNext={noop}
      />
    </Cell>
  );
};

const Narrow: FC<NarrowProps> = props => {
  const { candidate } = props;

  return (
    <NarrowBox role="none" style={{ h: NARROW_H }}>
      <ScreenMask corner="r16" w={NARROW_W} h={800}>
        <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: NARROW_W })} hasDock={false} testID={`np-narrow-${candidate}-desktop`} />
      </ScreenMask>
      <NowPlayingIndicator
        candidate={candidate}
        state="playing"
        track={NOW_PLAYING_LONG}
        elapsed={ELAPSED}
        isOpen={false}
        screenWidth={NARROW_W}
        isAnimated={false}
        rate={NOW_PLAYING_RATE}
        testID={`np-narrow-${candidate}`}
        onToggle={noop}
        onPrevious={noop}
        onPlayPause={noop}
        onNext={noop}
      />
    </NarrowBox>
  );
};

const Compare: FC = () => {
  const k = useKnobs({
    candidate: knob<NowPlayingCandidate>("bar", ["bar", "tab", "line"]),
    state: knob<NowPlayingState>("playing", ["playing", "paused", "none"]),
    width: knob<string>("1440", ["1440", "1280"]),
    title: knob<Title>("short", ["short", "long"]),
    rate: knob<string>(String(NOW_PLAYING_RATE), NOW_PLAYING_RATES.map(String)),
  });
  const [index, setIndex] = useState(0);
  const [elapsed, setElapsed] = useState(ELAPSED);
  const [isOpen, setOpen] = useState(false);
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
          <ControlLabel>Candidate</ControlLabel>
          <SegmentedControl label="Candidate" options={CANDIDATES} value={k.candidate} size="small" testID="np-candidate" onChange={v => setKnobs({ candidate: v })} />
          <ControlLabel>Playing</ControlLabel>
          <SegmentedControl label="Playing" options={STATES} value={k.state} size="small" testID="np-state" onChange={v => setKnobs({ state: v })} />
          <Button size="small" testID="np-previous" onPress={() => step(-1)}>Previous</Button>
          <Button size="small" testID="np-play" onPress={playPause}>Play or Pause</Button>
          <Button size="small" testID="np-next" onPress={() => step(1)}>Next</Button>
          <SegmentedControl label="Title" options={TITLES} value={k.title} size="small" testID="np-title" onChange={v => setKnobs({ title: v })} />
          <SegmentedControl label="Screen" options={WIDTHS} value={k.width} size="small" testID="np-width" onChange={v => setKnobs({ width: v })} />
        </Controls>
        <Controls>
          <ControlLabel>The level reads the spectrum</ControlLabel>
          <SegmentedControl label="Readings a second" options={RATES} value={k.rate} size="small" testID="np-rate" onChange={v => setKnobs({ rate: v })} />
        </Controls>
        <Screen role="none" style={{ w: screenW, h: SCREEN_H }}>
          <ScreenMask corner="r16" w={screenW} h={SCREEN_H}>
            <Desktop layout="bar-and-dock" barFrame={barFrame("r16", "black", { ...DESKTOP_BAR, w: screenW })} testID="np-desktop" />
          </ScreenMask>
          <NowPlayingIndicator
            candidate={k.candidate}
            state={k.state}
            track={track}
            elapsed={Math.min(elapsed, track.length)}
            isOpen={isOpen && k.state !== "none"}
            screenWidth={screenW}
            isAnimated={isLive}
            rate={Number(k.rate)}
            testID="np-live"
            onToggle={() => setOpen(o => !o)}
            onPrevious={() => step(-1)}
            onPlayPause={playPause}
            onNext={() => step(1)}
          />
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
    <Section>Each candidate in each state, on a slice of the bar's middle</Section>
    <Strip>
      {CANDIDATES.map(c => <Head key={c.value}>{c.label}</Head>)}
    </Strip>
    {ROWS.map(row => (
      <Block key={row.caption} role="none">
        <Caption>{row.caption}</Caption>
        <Strip>
          {CANDIDATES.map(c => <Still key={c.value} candidate={c.value} row={row} />)}
        </Strip>
      </Block>
    ))}
  </Main>
);

const Narrows: FC = () => (
  <Main>
    <Section>On a 1280 pt screen, with the menus and the status, a long title playing</Section>
    {CANDIDATES.map(c => (
      <Block key={c.value} role="none">
        <Caption>{c.label}</Caption>
        <Narrow candidate={c.value} />
      </Block>
    ))}
  </Main>
);

export const NowPlayingCompare = entry("Desktop: now playing in the black bar (compare)", () => <Compare />,
  { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const NowPlayingStates = entry("Desktop: now playing in the black bar, every state (compare)", () => <States />,
  { group: GROUP, size: [1440, 900], padding: 24, background: "sunken" });

export const NowPlayingNarrow = entry("Desktop: now playing in the black bar, a 1280 pt screen (compare)", () => <Narrows />,
  { group: GROUP, size: [1328, 520], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
