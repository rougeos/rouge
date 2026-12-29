// A video in a window (test/video.py): nothing is open at first. A button opens each file of VIDEO_DIR,
// one opens the clips of VIDEO_CLIPS one after the other, others play, pause and seek it, and lines say what `useVideo` tells. The person's close takes the
// window away, and the app goes on without one.
import { useEffect, useState, type FC } from "react";
import { render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Row, useVideo, Video } from "../../src/index.ts";

//
// Types.
//

interface Opened {
  readonly name: string;
  /** The same file opened anew, as an app's button to try again does it. */
  readonly tries?: number;
  /** A place to begin at, asked for as soon as the file is. */
  readonly at?: number;
}

//
// Constants.
//

const DIR = process.env.VIDEO_DIR ?? "";

const CLIPS = (process.env.VIDEO_CLIPS ?? "").split(",");

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface PlayerProps {
  readonly name: string;
  readonly at?: number;
}

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  p-[10px]
  gap-[10px]
  flex
  flex-col
  items-start
  bg-white
`;

const Box = tiwi.view`
  w-[400px]
  h-[300px]
  shrink-0
`;

const Line = tiwi(Row)`
  gap-2
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const Player: FC<PlayerProps> = props => {
  const { name, at } = props;
  const video = useVideo(`${DIR}/${name}`);
  const { state, isPlaying, position, duration, play, pause, seek } = video;

  useEffect(() => {
    if (at !== undefined) {
      seek(at);
    }
  }, []);

  return (
    <>
      <Box>
        <Video video={video} testID="video" />
      </Box>
      <Line>
        <Button testID="play" onPress={play}>Play</Button>
        <Button testID="pause" onPress={pause}>Pause</Button>
        <Button testID="seek" onPress={() => seek(2.5)}>To 2.5</Button>
        <Button testID="near-end" onPress={() => seek(5.5)}>To 5.5</Button>
      </Line>
      <Line>
        <Out id="state" value={state} />
        <Out id="playing" value={isPlaying ? "yes" : "no"} />
        <Out id="position" value={position.toFixed(2)} />
        <Out id="duration" value={duration?.toFixed(2) ?? "none"} />
      </Line>
    </>
  );
};

const App: FC = () => {
  const [isOpen, setIsOpen] = useState(true);
  const [opened, setOpened] = useState<Opened>();
  const [next, setNext] = useState(0);

  const openNext = () => {
    setOpened({ name: CLIPS[next] ?? "" });
    setNext(next + 1);
  };

  return isOpen ? (
    <Window id="main" title="Video" size={{ width: 560, height: 480 }} onClose={() => setIsOpen(false)}>
      <Page>
        <Line>
          <Button testID="open-wide" onPress={() => setOpened({ name: "wide.webm" })}>Wide</Button>
          <Button testID="open-tall" onPress={() => setOpened({ name: "tall.webm" })}>Tall</Button>
          <Button testID="open-at" onPress={() => setOpened({ name: "wide.webm", at: 3.5 })}>At 3.5</Button>
          <Button testID="open-noise" onPress={() => setOpened({ name: "noise.webm" })}>Noise</Button>
          <Button testID="open-missing" onPress={() => setOpened({ name: "missing.webm" })}>Missing</Button>
          <Button testID="open-next" onPress={openNext}>Next</Button>
          <Button testID="try-again" onPress={() => setOpened(now => now && { ...now, tries: (now.tries ?? 0) + 1 })}>Again</Button>
        </Line>
        {opened ? <Player key={`${opened.at} ${opened.tries}`} name={opened.name} at={opened.at} /> : undefined}
      </Page>
    </Window>
  ) : undefined;
};

render(<App />);
