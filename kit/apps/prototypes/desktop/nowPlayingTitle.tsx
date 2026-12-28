// The title and the artist of what is playing (T313), on one line (the title, then the artist in
// the quieter ink) or two (the title over the artist), on black. A text too long for its place
// fades out at its end instead of ending in an ellipsis (the owner, 2026-12-21: "we need to
// fade-truncate the end of the title/band name if too long"). When the track changes the new
// text comes in with a blur fade where the old one leaves with one ("We need to blurfade when the
// text changes"), with the library's CrossFade (the owner, 2026-12-21: "We need to be able to use
// the standard crossfade control"), whose one behaviour for quick changes the owner chose in T342.
// The title and the artist each cross-fade on their own, keyed by their own text, so that the one
// that stays the same does not fade (the owner, 2026-12-22: "Could we maybe have the title and
// artist as two different crossblurfade so that they don't animate when one doens't change?"), and
// each box takes its new width on a spring, with what is around it (T194; everywhere since T338, the
// owner, 2026-12-26: "The width of the element should animate. Right now the other elements around it
// jump, which is not what we want."). A picture can hold a moment of the change (`change`), drawn
// here since a cross-fade cannot be held.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Constants.
//

/** The share of a one-line place the title may take when the artist needs the rest. */
const TITLE_SHARE = 0.62;

//
// Props.
//

interface NowPlayingTitleProps {
  readonly track: NowPlayingTrack;
  /** One line, or the title over the artist. */
  readonly lines: "one" | "two";
  /** The widest it is drawn; a longer text fades out at its end. */
  readonly maxWidth: number;
  /** Paused: drawn in the secondary ink. */
  readonly isDim?: boolean;
  /** A picture of the change, `at` its share (0 the old track whole, 1 the new one). */
  readonly change?: { readonly from: NowPlayingTrack; readonly at: number };
  /** Its box's test id; its lines' are `<id>-title` and `<id>-artist`. */
  readonly testID?: string;
}

//
// Style.
//

// Its lines and their places take a new text's width on the cross-fade's own spring: what is inside
// follows the curve of the box it is in.
const Frame = tiwi.view`
  relative
  motion-resize
`;

const Lines = tiwi.view`
  flex
  flex-col
`;

// A layer of a held moment of the change: the new text in place, the old one over it.
const Layer = tiwi.view`
  flex
  flex-col
`;

const Line = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
`;

// A text's place: as wide as the text up to its widest, the text's end fading out over 16 pt when
// it does not fit (the edge fade of a sideways scroller, none at its start and none at rest when
// the text fits: a stand-in for a fade on truncated text, which the framework does not have yet).
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-e-4
  scroll-fade-min-0
`;

const LineTitle = tiwi.text`
  shrink-0
  text-[13px]
  leading-4
  font-medium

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
`;

// On two lines, in the panel: the title and the artist in one size, the larger of the panel's two
// (the owner, 2026-12-21: "let's try two font sizes. One bigger for title/artist, and one smaller
// for the times"), the title told apart by its weight and ink.
const Title = tiwi.text`
  shrink-0
  text-[13px]
  leading-4
  font-semibold

  ${{
    dim: {
      no: `text-white/90`,
      yes: `text-white/55`,
    },
  }}
`;

const Artist = tiwi.text`
  shrink-0
  text-[13px]
  leading-4
  text-white/55
`;

//
// Component.
//

export const NowPlayingTitle: FC<NowPlayingTitleProps> = props => {
  const { track, lines, maxWidth, isDim, change, testID } = props;
  const h = lines === "one" ? 16 : 32;
  const dim = isDim ? "yes" : "no";
  const titleW = lines === "one" ? Math.round(maxWidth * TITLE_SHARE) : maxWidth;
  const artistW = lines === "one" ? Math.round(maxWidth * (1 - TITLE_SHARE)) - 8 : maxWidth;
  const title = (t: NowPlayingTrack) => (
    <Fade horizontal role="none" style={{ max_w: titleW }}>
      {lines === "one" ? <LineTitle $dim={dim}>{t.title}</LineTitle> : <Title $dim={dim}>{t.title}</Title>}
    </Fade>
  );
  const artist = (t: NowPlayingTrack) => (
    <Fade horizontal role="none" style={{ max_w: artistW }}>
      {lines === "one" ? <LineArtist>{t.artist}</LineArtist> : <Artist>{t.artist}</Artist>}
    </Fade>
  );
  const arranged = (first: ReactNode, second: ReactNode) =>
    lines === "one" ? <Line role="none" style={{ max_w: maxWidth }}>{first}{second}</Line> : <Lines role="none">{first}{second}</Lines>;

  if (change) {
    const { from, at } = change;
    return (
      <Frame role="none" style={{ h }}>
        <Layer role="none" style={{ opacity: at, blur: 3 * (1 - at) }}>{arranged(title(track), artist(track))}</Layer>
        <Layer role="none" style={{ abs: [0, 0], opacity: 1 - at, blur: 3 * at }}>{arranged(title(from), artist(from))}</Layer>
      </Frame>
    );
  }

  // The text's fade-truncating place is inside each of a CrossFade's layers rather than around the
  // CrossFade: so that a place shrinking or widening on the spring never cuts the leaving text or
  // wipes the arriving one in at its moving edge, each layer keeping its own width and its own fade
  // while it crosses. The CrossFade's box, and what is around it, take the new width on the spring
  // (the owner, 2026-12-22: "when the title changes, it's width changes instantly instead of
  // animating", and "The text change move is still glitchy").
  return (
    <Frame role="none" style={{ h }} testID={testID}>
      {arranged(
        <CrossFade contentKey={track.title} duration={300} testID={testID && `${testID}-title`}>{title(track)}</CrossFade>,
        <CrossFade contentKey={track.artist} duration={300} testID={testID && `${testID}-artist`}>{artist(track)}</CrossFade>,
      )}
    </Frame>
  );
};
