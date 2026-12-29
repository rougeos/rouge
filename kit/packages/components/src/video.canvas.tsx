// Video: what a screen has of a video in each of its states. Nothing plays here, so each box is black,
// and the line under it is what `useVideo` tells.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button } from "./button.tsx";
import { Column } from "./column.tsx";
import { Preview } from "./preview.tsx";
import { Row } from "./row.tsx";
import { Text } from "./text.tsx";
import { useVideo, type VideoController } from "./useVideo.ts";
import { Video } from "./video.tsx";

//
// Constants.
//

const nothing = () => {};

const STATES: readonly Omit<VideoController, "source" | "play" | "pause" | "seek">[] = [
  { state: "opening", isPlaying: false, position: 0 },
  { state: "ready", isPlaying: false, duration: 95, position: 0 },
  { state: "ready", isPlaying: true, duration: 95, position: 41 },
  { state: "ended", isPlaying: false, duration: 95, position: 95 },
  { state: "unsupported", isPlaying: false, position: 0 },
  { state: "unreadable", isPlaying: false, position: 0 },
  { state: "busy", isPlaying: false, position: 0 },
];

//
// Style.
//

const Grid = tiwi(Row)`
  flex-wrap
  gap-4
  w-[720px]
`;

const Cell = tiwi(Column)`
  gap-2
  w-56
`;

const Box = tiwi.view`
  w-56
  h-32
`;

const Bar = tiwi(Row)`
  items-center
  gap-2
`;

const Told = tiwi(Text)`
  text-xs
  text-secondary
`;

//
// Component.
//

const Screen: FC = () => {
  const video = useVideo("film.webm");
  const { state, isPlaying, position, duration, play, pause } = video;

  return (
    <Cell>
      <Box>
        <Video video={video} />
      </Box>
      <Bar>
        <Button isDisabled={state !== "ready" && state !== "ended"} onPress={isPlaying ? pause : play}>
          {isPlaying ? "Pause" : "Play"}
        </Button>
        <Told>{`${state}, ${position} of ${duration ?? "?"} s`}</Told>
      </Bar>
    </Cell>
  );
};

//
// Entries.
//

export const VideoStates = entry("Video", () => (
  <Preview>
    <Grid>
      {STATES.map((now, i) => (
        <Fakes key={i} fakes={[fake(useVideo, () => ({ ...now, source: "", play: nothing, pause: nothing, seek: nothing }))]}>
          <Screen />
        </Fakes>
      ))}
    </Grid>
  </Preview>
), { group: "Components/Video", size: "content" });
