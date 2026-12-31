// The now-playing indicator in the black bar (desktop/nowPlayingIndicator.tsx, T313) under test
// (test/behaviour.py, now_playing_checks): a 1000 pt screen with the bar's black across its top,
// the item in its middle with the entry's settled motion (NOW_PLAYING_GROW), and under it a button
// to take the focus and one that steps the track while the panel stays in (T338). Previous and
// Next in the panel step through the made-up tracks too, as in the entry. The
// checks see the item's name and place, that a press or the pointer brings the panel out from a
// pill around the item to its place, how the shape comes to rest, that Next in the panel changes
// the title, and that the panel goes back when the pointer leaves.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";
import { NowPlayingIndicator } from "../../desktop/nowPlayingIndicator.tsx";
import { NOW_PLAYING_GROW, NOW_PLAYING_RATE, NOW_PLAYING_TRACKS } from "../../desktop/nowPlaying.ts";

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
  p-6
  rounded-2xl
  bg-surface-1
`;

const Buttons = tiwi(Row)`
  gap-3
`;

//
// Component.
//

const App: FC = () => {
  const [index, setIndex] = useState(0);
  const [isPlaying, setPlaying] = useState(true);
  const count = NOW_PLAYING_TRACKS.length;
  const track = NOW_PLAYING_TRACKS[index % count];

  return (
    <Layout>
      <Area role="none">
        <Buttons role="none">
          <Button testID="np-other">Other</Button>
          <Button testID="np-next" onPress={() => setIndex(i => (i + 1) % count)}>Next</Button>
        </Buttons>
      </Area>
      <NowPlayingIndicator
        state={isPlaying ? "playing" : "paused"}
        track={track}
        elapsed={72}
        screenWidth={1000}
        barHeight={28}
        isAnimated={false}
        rate={NOW_PLAYING_RATE}
        grow={NOW_PLAYING_GROW}
        testID="np"
        onPrevious={() => setIndex(i => (i - 1 + count) % count)}
        onPlayPause={() => setPlaying(p => !p)}
        onNext={() => setIndex(i => (i + 1) % count)}
      />
    </Layout>
  );
};

render(<App />);
