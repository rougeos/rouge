// A new song's title coming down out of the notch (T614), at the three speeds to choose from, one
// above the other, the same change of song on all three at once. The owner, 2026-12-26: "Show me
// what you're talking about in a preview.", and of the motion, 2026-12-28: "Just like with the now
// playing card, the content should come down as it blurs." The slider holds all three at the
// same moment (the owner, 2026-12-27: "Can you add a slider so that I can see a specific frame of
// the animation?"), drawn from the numbers they move on (notch-title-moment.ts). The songs are
// made up.
import { useEffect, useState, type FC } from "react";
import { entry, isSnapshot, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row, SegmentedControl, Slider } from "@rouge-kit/components";
import type { NotchTitlePace } from "./barFillet.tsx";
import { NowPlayingNotch } from "./nowPlayingNotch.tsx";
import { NOW_PLAYING_NOTCH_GROW, NOW_PLAYING_RATE, NOW_PLAYING_TRACKS } from "./nowPlaying.ts";

//
// Constants.
//

const CELL_W = 520;
const BAR = 28;
const NOTCH_W = 200;
/** Where the song is, in seconds. */
const ELAPSED = 72;

/** A step of the slider: a frame of a 120 Hz screen. The slowest of the three rests by the last. */
const FRAME_MS = 1000 / 120;
const LAST_FRAME = 90;
/** Where the slider starts: the three are well apart. */
const FIRST_SHOWN = 12;

/** From one change of song to the next: the title shows for 3 s, then the bar rests. */
const EVERY_MS = 5000;

const PACES: { pace: NotchTitlePace; name: string; note: string }[] = [
  { pace: "quick", name: "0.15 s", note: "the black's speed today" },
  { pace: "standard", name: "0.3 s", note: "our standard for a change of size; recommended" },
  { pace: "slow", name: "0.5 s", note: "as it was first written" },
];

const PLAYS = [
  { value: "on", label: "By itself" },
  { value: "off", label: "When I press" },
  { value: "frame", label: "One frame" },
];

const WAYS = [
  { value: "out", label: "Growing" },
  { value: "back", label: "Going back" },
];

//
// Style.
//

const Layout = tiwi(Column)`
  w-[520px]
  gap-5
`;

const Intro = tiwi.text`
  text-sm
  text-secondary
  whitespace-normal
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
`;

const SliderBox = tiwi.view`
  grow
`;

const Moment = tiwi.text`
  w-[132px]
  shrink-0
  text-xs
  text-secondary
  tabular-nums
`;

const Option = tiwi(Column)`
  gap-1.5
`;

const Heading = tiwi(Row)`
  items-baseline
  gap-2
`;

const Name = tiwi.text`
  text-sm
  font-semibold
`;

const Remark = tiwi.text`
  text-xs
  text-secondary
`;

// The top of a screen: the black bar, which the notch is part of, and the wallpaper under it.
const Cell = tiwi.view`
  relative
  w-full
  h-[84px]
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

const NotchSpeed: FC = () => {
  const k = useKnobs({
    plays: knob<string>("on", ["on", "off", "frame"]),
    way: knob<string>("out", ["out", "back"]),
    frame: knob<number>(FIRST_SHOWN),
  });
  const [index, setIndex] = useState(0);
  const track = NOW_PLAYING_TRACKS[index % NOW_PLAYING_TRACKS.length];
  const before = NOW_PLAYING_TRACKS[(index + NOW_PLAYING_TRACKS.length - 1) % NOW_PLAYING_TRACKS.length];
  const isFrame = k.plays === "frame";
  const title = { at: k.frame * FRAME_MS, isReturning: k.way === "back", from: before };
  const isLive = !isSnapshot();
  const isByItself = isLive && k.plays === "on";
  const next = () => setIndex(i => i + 1);

  // Counted from the last change, so that a press does not run into the next one.
  useEffect(() => {
    if (!isByItself) return;
    const t = setTimeout(next, EVERY_MS);
    return () => clearTimeout(t);
  }, [isByItself, index]);

  return (
    <Layout>
      <Intro>When the song changes, the new title comes down out of a laptop's notch with the black, its blur clearing on the way, then goes back up the same way. The artwork and the level come down with it. The thin outline shows where the notch is: nothing behind it is seen, as on the real one.</Intro>
      <Controls role="none">
        <SegmentedControl label="The song changes" options={PLAYS} value={k.plays} size="small" testID="notch-speed-plays" onChange={v => setKnobs({ plays: v })} />
        <Button size="small" testID="notch-speed-next" onPress={next}>Next Song</Button>
      </Controls>
      <Controls role="none">
        <SegmentedControl label="Which way" options={WAYS} value={k.way} size="small" testID="notch-speed-way" onChange={v => setKnobs({ way: v, plays: "frame" })} />
        <SliderBox role="none">
          <Slider label="Frame" value={k.frame} min={0} max={LAST_FRAME} step={1} size="small" testID="notch-speed-frame" onChange={v => setKnobs({ frame: v, plays: "frame" })} />
        </SliderBox>
        <Moment>{`Frame ${k.frame}, at ${((k.frame * FRAME_MS) / 1000).toFixed(3)} s`}</Moment>
      </Controls>
      {PACES.map(p => (
        <Option key={p.pace} role="group" aria-label={p.name}>
          <Heading role="none">
            <Name>{p.name}</Name>
            <Remark>{p.note}</Remark>
          </Heading>
          <Cell role="none">
            <Wallpaper role="none" style={{ abs: [0, BAR], w: CELL_W, h: 84 - BAR }} />
            <NowPlayingNotch
              state="playing"
              track={track}
              elapsed={ELAPSED}
              screenWidth={CELL_W}
              notchWidth={NOTCH_W}
              hasOutline
              isAnimated={isLive && !isFrame}
              rate={NOW_PLAYING_RATE}
              grow={NOW_PLAYING_NOTCH_GROW}
              titlePace={p.pace}
              still={isFrame ? { isShowingTitle: true, title } : isLive ? undefined : { isShowingTitle: true }}
              testID={`notch-speed-${p.pace}`}
              onPrevious={noop}
              onPlayPause={noop}
              onNext={next}
            />
          </Cell>
        </Option>
      ))}
    </Layout>
  );
};

// It plays by itself, so the first-frame check leaves it out.
export const NowPlayingNotchSpeed = entry("Desktop: a new song's title under the notch, three speeds", () => <NotchSpeed />,
  { group: "Prototypes/Desktop", size: [568, 560], padding: 24, background: "sunken", moving: true });
