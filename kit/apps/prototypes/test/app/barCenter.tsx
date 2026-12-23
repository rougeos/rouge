// The middle of the black bar as one system (desktop/barCenter.tsx, T194) under test
// (test/bar_center.py): a 1000 pt screen with the bar's black across its top, BarCenter in its
// middle with the settled design's values (the pill from half its size on the now-playing
// spring, the title and the artist cross-fading on their own), something playing, and buttons
// under it that make system changes, step the track and hold the panel out as the entry's switch
// does. A line under the buttons names what the middle holds, for the checks to read.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";
import { BarCenter } from "../../desktop/barCenter.tsx";
import { BAR_H, BAR_STEPS, type SystemChange, type SystemReport } from "../../desktop/bar-center.ts";
import type { BarCenterHolds } from "../../desktop/useBarCenter.ts";
import { NOW_PLAYING_TRACKS } from "../../desktop/nowPlaying.ts";
import { NowPlayingTextChangeContext } from "../../desktop/nowPlayingTitle.tsx";

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
  h-full
  bg-black
`;

const Area = tiwi(Column)`
  absolute
  top-7
  start-0
  end-0
  bottom-0
  justify-end
  gap-3
  p-6
  rounded-2xl
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  gap-3
`;

const Holds = tiwi.text`
  text-xs
  text-secondary
`;

//
// Component.
//

const App: FC = () => {
  const [index, setIndex] = useState(0);
  const [isPlaying, setPlaying] = useState(true);
  const [volume, setVolume] = useState(9);
  const [brightness, setBrightness] = useState(12);
  const [isMicMuted, setMicMuted] = useState(false);
  const [isPanelHeld, setPanelHeld] = useState(false);
  const [report, setReport] = useState<SystemReport | undefined>(undefined);
  const [holds, setHolds] = useState<BarCenterHolds>("rest");
  const count = NOW_PLAYING_TRACKS.length;
  const track = NOW_PLAYING_TRACKS[index % count];
  const send = (change: SystemChange) => setReport(r => ({ serial: (r?.serial ?? 0) + 1, change }));
  const raiseVolume = () => {
    const step = Math.min(BAR_STEPS, volume + 1);
    setVolume(step);
    send({ kind: "volume", level: step / BAR_STEPS, isMuted: false });
  };
  const raiseBrightness = () => {
    const step = Math.min(BAR_STEPS, brightness + 1);
    setBrightness(step);
    send({ kind: "brightness", level: step / BAR_STEPS });
  };
  const toggleMic = () => {
    setMicMuted(!isMicMuted);
    send({ kind: "microphone", isMuted: !isMicMuted });
  };

  return (
    <Layout>
      <Area role="none">
        <Buttons role="none">
          <Button testID="bc-volume" onPress={raiseVolume}>Volume Up</Button>
          <Button testID="bc-brightness" onPress={raiseBrightness}>Brightness Up</Button>
          <Button testID="bc-mic" onPress={toggleMic}>Microphone</Button>
          <Button testID="bc-next" onPress={() => setIndex(i => (i + 1) % count)}>Next</Button>
          <Button testID="bc-hold" onPress={() => setPanelHeld(h => !h)}>Hold the Panel</Button>
        </Buttons>
        <Holds testID="bc-holds">{`Holds: ${holds}`}</Holds>
      </Area>
      <NowPlayingTextChangeContext.Provider value="separate">
        <BarCenter
          playback={isPlaying ? "playing" : "paused"}
          track={track}
          elapsed={72}
          report={report}
          screenWidth={1000}
          barHeight={BAR_H}
          notchWidth={undefined}
          hasOutline={false}
          whilePanel="inPanel"
          isReduced={false}
          isPanelHeld={isPanelHeld}
          isAnimated={false}
          still={undefined}
          testID="bc"
          onHoldsChange={h => setHolds(h)}
          onPrevious={() => setIndex(i => (i - 1 + count) % count)}
          onPlayPause={() => setPlaying(p => !p)}
          onNext={() => setIndex(i => (i + 1) % count)}
        />
      </NowPlayingTextChangeContext.Provider>
    </Layout>
  );
};

render(<App />);
