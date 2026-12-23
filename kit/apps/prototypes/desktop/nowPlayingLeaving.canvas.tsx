// What the renderer's repair of T338 changes in the now playing item the owner accepted (T313): as the
// track changes, the old title fades where it stands, where it first jumped to the side. Both run at
// once on today's renderer: the item as it is, and a stand-in for the repaired one, whose text is
// drawn by this entry in a box of a fixed width, so that nothing around it can move it. For the
// owner's answer only: it goes when they have given it.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CrossFade, Row } from "@rouge-kit/components";
import { DESKTOP_BAR } from "./desktop.canvas.tsx";
import { NowPlayingIndicator } from "./nowPlayingIndicator.tsx";
import { NowPlayingTextChangeContext, NowPlayingTitle } from "./nowPlayingTitle.tsx";
import { NOW_PLAYING_GROW, NOW_PLAYING_RATE, NOW_PLAYING_TRACKS, type NowPlayingTrack } from "./nowPlaying.ts";

//
// Constants.
//

const CELL_W = 680;
const CELL_H = 72;

/** The item's own values (nowPlayingIndicator.tsx): the widest it is, and its text's widest. */
const ITEM_MAX = 380;
const TEXT_MAX = ITEM_MAX - 16 - 16 - 8 - 8 - 10;

/** The text's height, and what the item has before it (its padding and the artwork) and after it
 *  (the level and its padding). */
const TEXT_H = 16;
const BEFORE = 8 + 16;
const AFTER = 10 + 8;

const COUNT = NOW_PLAYING_TRACKS.length;

//
// Props.
//

interface SideProps {
  readonly label: string;
  readonly track: NowPlayingTrack;
  /** The text is drawn by this entry, where the repair draws it. */
  readonly isRepaired: boolean;
  readonly testID: string;
}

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

const Labeled = tiwi(Column)`
  gap-1.5
`;

const Label = tiwi.text`
  text-sm
  font-semibold
  text-secondary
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

const Text = tiwi.view`
  absolute
`;

const Place = tiwi(Row)`
  items-center
  justify-center
  gap-2
`;

const Room = tiwi.view`
  shrink-0
`;

//
// Component.
//

const noop = () => {};

const Side: FC<SideProps> = props => {
  const { label, track, isRepaired, testID } = props;

  return (
    <Labeled>
      <Label>{label}</Label>
      <Cell role="none" style={{ w: CELL_W, h: CELL_H }}>
        <Wallpaper role="none" style={{ abs: [0, DESKTOP_BAR.h], w: CELL_W, h: CELL_H - DESKTOP_BAR.h }} />
        <NowPlayingTextChangeContext.Provider value={isRepaired ? "unseen" : "together"}>
          <NowPlayingIndicator
            state="playing"
            track={track}
            elapsed={0}
            screenWidth={CELL_W}
            isAnimated={false}
            rate={NOW_PLAYING_RATE}
            grow={NOW_PLAYING_GROW}
            center={{ isPanelBlocked: true, isPanelHeld: false, panelFooter: undefined, onPanelWanted: noop }}
            testID={testID}
            onPrevious={noop}
            onPlayPause={noop}
            onNext={noop}
          />
        </NowPlayingTextChangeContext.Provider>
        {isRepaired ? (
          <Text role="none" style={{ abs: [(CELL_W - ITEM_MAX) / 2, (DESKTOP_BAR.h - TEXT_H) / 2], w: ITEM_MAX, h: TEXT_H }}>
            <CrossFade contentKey={track.id} duration={300} resize="instant" testID={`${testID}-stand-in`}>
              <Place role="none" style={{ w: ITEM_MAX, h: TEXT_H }}>
                <Room role="none" style={{ w: BEFORE, h: TEXT_H }} />
                <NowPlayingTitle track={track} lines="one" maxWidth={TEXT_MAX} change={{ from: track, at: 1 }} />
                <Room role="none" style={{ w: AFTER, h: TEXT_H }} />
              </Place>
            </CrossFade>
          </Text>
        ) : null}
      </Cell>
    </Labeled>
  );
};

const Leaving: FC = () => {
  const [index, setIndex] = useState(0);
  const track = NOW_PLAYING_TRACKS[index % COUNT]!;

  return (
    <Layout>
      <Look>Press Next Track and watch the old title as it fades. Today it first jumps 7 to 18 points to the side; repaired, it fades where it stands. The repaired one is a stand-in, on today's renderer.</Look>
      <Controls>
        <Button testID="npl-previous" onPress={() => setIndex(i => i + COUNT - 1)}>Previous Track</Button>
        <Button testID="npl-next" onPress={() => setIndex(i => i + 1)}>Next Track</Button>
      </Controls>
      <Side label="Today" track={track} isRepaired={false} testID="npl-today" />
      <Side label="Repaired, drawn as the repair does it" track={track} isRepaired testID="npl-repaired" />
    </Layout>
  );
};

export const NowPlayingLeaving = entry("Desktop: the old title as the track changes (compare)", () => <Leaving />,
  { group: "Prototypes/Desktop", size: [728, 368], padding: 24, background: "sunken" });
