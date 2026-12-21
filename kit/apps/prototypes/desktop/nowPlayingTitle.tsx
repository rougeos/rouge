// The title and the artist of what is playing (T313), on one line ("Title · Artist") or two (the
// title over the artist), on black. When the track changes the new one comes in with a blur fade
// and a little travel up, as the old one leaves up the same way. A picture can hold a moment of
// that change (`change`): the old one going and the new one coming, each at its share.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingTitleProps {
  readonly track: NowPlayingTrack;
  /** One line, or the title over the artist. */
  readonly lines: "one" | "two";
  /** The widest it is drawn; a longer title ends in an ellipsis. */
  readonly maxWidth: number;
  /** Paused: drawn in the secondary ink. */
  readonly isDim?: boolean;
  /** A picture of the change, `at` its share (0 the old track whole, 1 the new one). */
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
}

//
// Style.
//

const Frame = tiwi.view`
  relative
`;

const Block = tiwi.view`
  flex
  flex-col
  enter-slide-up
  exit-slide-up
  blur-fade
  duration-300
  ease-out
`;

const Still = tiwi.view`
  absolute
  flex
  flex-col
`;

const Coming = tiwi.view`
  flex
  flex-col
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

const LineTitle = tiwi.text`
  shrink
  text-[13px]
  leading-4
  font-medium
  truncate

  ${{
    dim: {
      no: `text-white/90`,
      yes: `text-white/55`,
    },
  }}
`;

const LineArtist = tiwi.text`
  shrink-0
  text-[13px]
  leading-4
  text-white/45
  truncate
`;

const Title = tiwi.text`
  text-[13px]
  leading-4
  font-semibold
  truncate

  ${{
    dim: {
      no: `text-white/90`,
      yes: `text-white/55`,
    },
  }}
`;

const Artist = tiwi.text`
  text-[11px]
  leading-[14px]
  text-white/55
  truncate
`;

//
// Component.
//

export const NowPlayingTitle: FC<NowPlayingTitleProps> = props => {
  const { track, lines, maxWidth, isDim, change } = props;
  const h = lines === "one" ? 16 : 30;
  const text = (t: NowPlayingTrack) =>
    lines === "one" ? (
      <Line role="none" style={{ max_w: maxWidth }}>
        <LineTitle $dim={isDim ? "yes" : "no"}>{t.title}</LineTitle>
        <LineArtist style={{ max_w: Math.round(maxWidth * 0.4) }}>{t.artist}</LineArtist>
      </Line>
    ) : (
      <>
        <Title $dim={isDim ? "yes" : "no"} style={{ max_w: maxWidth }}>{t.title}</Title>
        <Artist style={{ max_w: maxWidth }}>{t.artist}</Artist>
      </>
    );

  if (change) {
    const { from, at } = change;
    return (
      <Frame role="none" style={{ h }}>
        <Coming role="none" style={{ off: [0, 6 * (1 - at)], opacity: at, blur: 3 * (1 - at) }}>{text(track)}</Coming>
        <Still role="none" style={{ abs: [0, -6 * at], opacity: 1 - at, blur: 3 * at }}>{text(from)}</Still>
      </Frame>
    );
  }

  return (
    <Frame role="none" style={{ h }}>
      <Block key={track.id} role="none">{text(track)}</Block>
    </Frame>
  );
};
