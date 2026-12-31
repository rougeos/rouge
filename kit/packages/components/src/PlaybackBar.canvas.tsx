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
  readonly hasTimes: boolean;
}

const CASES: readonly Case[] = [
  { name: "Paused", position: 34, length: LENGTH, canSeek: true, hasTimes: true },
  { name: "Start", position: 0, length: LENGTH, canSeek: true, hasTimes: true },
  { name: "End", position: LENGTH, length: LENGTH, canSeek: true, hasTimes: true },
  { name: "Cannot seek", position: 34, length: LENGTH, canSeek: false, hasTimes: true },
  { name: "Length not known", position: 34, length: undefined, canSeek: true, hasTimes: true },
  { name: "No times", position: 34, length: LENGTH, canSeek: true, hasTimes: false },
];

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
      <PlaybackBar className="flex-1" label="Position" itemKey={1} position={position} length={LENGTH} canSeek hasTimes testID="live"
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
          <PlaybackBar className="flex-1" label="Position" itemKey={1} position={c.position} length={c.length} canSeek={c.canSeek} hasTimes={c.hasTimes} onSeek={() => {}} />
        </State>
      ))}
      <Dark>
        {CASES.map(c => (
          <State key={c.name}>
            <DarkName>{c.name}</DarkName>
            <PlaybackBar className="flex-1" label="Position" itemKey={1} position={c.position} length={c.length} canSeek={c.canSeek} hasTimes={c.hasTimes} isOnDarkGround onSeek={() => {}} />
          </State>
        ))}
      </Dark>
    </Sample>
  </Preview>
), { group: "Components/Playback bar", size: "content" });
