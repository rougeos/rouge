// The now playing item as the track changes (T338): the title and the artist each cross-fade, and the
// item takes its new width on the spring, so that the artwork, the artist and the level move to their
// new places (the owner, 2026-12-26: "The width of the element should animate. Right now the other
// elements around it jump, which is not what we want."). It is the change the owner settled for the
// bar's middle on 2026-12-22 (T194, `separate`), here on the plain item (T313), which never had it.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Row } from "@rouge-kit/components";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { NowPlayingIndicator } from "./nowPlayingIndicator.tsx";
import { NowPlayingTextChangeContext } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_GROW, NOW_PLAYING_RATE, NOW_PLAYING_TRACKS } from "./nowPlaying.ts";

//
// Constants.
//

const CELL_W = 680;
const CELL_H = 72;

const COUNT = NOW_PLAYING_TRACKS.length;

//
// Style.
//

const Layout = tiwi(Column)`
  gap-6
`;

const Controls = tiwi(Row)`
  items-center
  gap-2
`;

const Look = tiwi.text`
  w-[680px]
  text-sm
  text-primary
  whitespace-normal
`;

const Cell = tiwi.view`
  relative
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

const Leaving: FC = () => {
  const [index, setIndex] = useState(0);
  const track = NOW_PLAYING_TRACKS[index % COUNT]!;

  return (
    <Layout>
      <Look>Press Next Track and watch the item's width, and the artwork and the bars beside the text.</Look>
      <Controls>
        <Button testID="npl-previous" onPress={() => setIndex(i => i + COUNT - 1)}>Previous Track</Button>
        <Button testID="npl-next" onPress={() => setIndex(i => i + 1)}>Next Track</Button>
      </Controls>
      <Cell role="none" style={{ w: CELL_W, h: CELL_H }}>
        <Wallpaper role="none" style={{ abs: [0, DESKTOP_BAR.h], w: CELL_W, h: CELL_H - DESKTOP_BAR.h }} />
        <NowPlayingTextChangeContext.Provider value="separate">
          <NowPlayingIndicator
            state="playing"
            track={track}
            elapsed={0}
            screenWidth={CELL_W}
            isAnimated={false}
            rate={NOW_PLAYING_RATE}
            grow={NOW_PLAYING_GROW}
            center={{ isPanelBlocked: true, isPanelHeld: false, panelFooter: undefined, onPanelWanted: noop }}
            testID="npl"
            onPrevious={noop}
            onPlayPause={noop}
            onNext={noop}
          />
        </NowPlayingTextChangeContext.Provider>
      </Cell>
    </Layout>
  );
};

export const NowPlayingLeaving = entry("Desktop: now playing as the track changes", () => <Leaving />,
  { group: "Prototypes/Desktop", size: [728, 200], padding: 24, background: "sunken" });
