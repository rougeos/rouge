// PlaybackBar: a video that plays and can be pressed, and its states, in an app's window in light
// and in dark, and on a dark ground (the menu bar's panel, a player's controls over its picture).
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { PlaybackBar } from "./playbackBar.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";

//
// Constants.
//

const LENGTH = 96;

interface Case {
  readonly name: string;
  readonly position: number;
  readonly length: number | undefined;
  readonly canSeek: boolean;
  readonly times: "left" | "total" | undefined;
}

const CASES: readonly Case[] = [
  { name: "Paused", position: 34, length: LENGTH, canSeek: true, times: "left" },
  { name: "Start", position: 0, length: LENGTH, canSeek: true, times: "left" },
  { name: "End", position: LENGTH, length: LENGTH, canSeek: true, times: "left" },
  { name: "Total", position: 34, length: LENGTH, canSeek: true, times: "total" },
  { name: "Hours, left", position: 3932, length: 7260, canSeek: true, times: "left" },
  { name: "Hours, total", position: 332, length: 7260, canSeek: true, times: "total" },
  { name: "Cannot seek", position: 34, length: LENGTH, canSeek: false, times: "left" },
  { name: "Length not known", position: 34, length: undefined, canSeek: true, times: "left" },
  { name: "No times", position: 34, length: LENGTH, canSeek: true, times: undefined },
];

/** Hours and both times, in ever less room. */
const NARROW: readonly number[] = [260, 210, 180, 140];

/** Places near the two ends of a line 200 pt long that stands for 200 s: a second is a point. */
const ENDS: readonly number[] = [0, 1, 3, 6, 12, 199, 200];

//
// Style.
//

const Sample = tiwi(Column)`
  gap-4
  w-[420px]
`;

const State = tiwi(Row)`
  items-center
  gap-4
`;

const Name = tiwi.text`
  w-28
  text-xs
  text-secondary
`;

const Dark = tiwi(Column)`
  gap-4
  p-4
  rounded-lg
  corner-continuous
  bg-black
`;

const DarkName = tiwi.text`
  w-28
  text-xs
  text-white/60
`;

//
// Component.
//

/** A player made up here: it plays, pauses and goes where it is asked. */
const Live: FC = () => {
  const [position, setPosition] = useState(() => ({ seconds: 34, at: performance.now(), rate: 0 }));
  const isPlaying = position.rate !== 0;
  const at = (seconds: number, rate: number) => setPosition({ seconds, at: performance.now(), rate });

  return (
    <State>
      <Button testID="live-play" onPress={() => at(Math.min(LENGTH, position.seconds + ((performance.now() - position.at) / 1000) * position.rate), isPlaying ? 0 : 1)}>
        {isPlaying ? "Pause" : "Play"}
      </Button>
      <PlaybackBar className="flex-1" label="Position" itemKey={1} position={position} length={LENGTH} canSeek times="total" testID="live"
        onSeek={seconds => at(seconds, position.rate)} />
    </State>
  );
};

//
// Entries.
//

export const PlaybackBars = entry("Playback bar", () => (
  <Preview>
    <Sample>
      <Live />
      {CASES.map(c => (
        <State key={c.name}>
          <Name>{c.name}</Name>
          <PlaybackBar className="flex-1" label="Position" itemKey={1} position={c.position} length={c.length} canSeek={c.canSeek} times={c.times} onSeek={() => {}} />
        </State>
      ))}
      {NARROW.map(w => (
        <State key={w}>
          <Name>{`${w} pt wide`}</Name>
          <PlaybackBar style={{ w }} label="Position" itemKey={1} position={3932} length={7260} canSeek times="total" onSeek={() => {}} />
        </State>
      ))}
      {ENDS.map(at => (
        <State key={at}>
          <Name>{`At ${at} pt`}</Name>
          <PlaybackBar style={{ w: 200 }} label="Position" itemKey={1} position={at} length={200} canSeek onSeek={() => {}} />
        </State>
      ))}
      <Dark>
        {ENDS.map(at => (
          <State key={at}>
            <DarkName>{`At ${at} pt`}</DarkName>
            <PlaybackBar style={{ w: 200 }} label="Position" itemKey={1} position={at} length={200} canSeek isOnDarkGround onSeek={() => {}} />
          </State>
        ))}
      </Dark>
      <Dark>
        {CASES.map(c => (
          <State key={c.name}>
            <DarkName>{c.name}</DarkName>
            <PlaybackBar className="flex-1" label="Position" itemKey={1} position={c.position} length={c.length} canSeek={c.canSeek} times={c.times} isOnDarkGround onSeek={() => {}} />
          </State>
        ))}
      </Dark>
    </Sample>
  </Preview>
), { group: "Components/Playback bar", size: "content" });
