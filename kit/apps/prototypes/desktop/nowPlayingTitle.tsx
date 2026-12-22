// The title and the artist of what is playing (T313), on one line (the title, then the artist in
// the quieter ink) or two (the title over the artist), on black. A text too long for its place
// fades out at its end instead of ending in an ellipsis (the owner, 2026-12-21: "we need to
// fade-truncate the end of the title/band name if too long"). When the track changes the new
// text comes in with a blur fade where the old one leaves with one ("We need to blurfade when the
// text changes"): by default with the library's CrossFade, each change starting at once (the
// owner, 2026-12-21: "We need to be able to use the standard crossfade control"); or, to compare
// (NowPlayingTextChangeContext), CrossFade as it ships, or as first written here, the old text's
// layer leaving and the new one's entering at once, which the owner had found better ("The
// next/previous crossblurfade is more glitchy than it was before [...] It was way better
// before."). A picture
// can hold a moment of that change (`change`), drawn here since a cross-fade cannot be held.
import { createContext, useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Context.
//

/** How the text changes on a new track, for the entries' switch: with CrossFade told to start
 *  each change at once (`interrupt`, the default), with the library's CrossFade as it ships
 *  (`library`: a change that arrives while one plays waits for it), or as first written here
 *  (`before`). `separate` (T194; the owner, 2026-12-22: "Could we maybe have the title and artist
 *  as two different crossblurfade so that they don't animate when one doens't change?"): the
 *  title and the artist each in their own CrossFade as it ships, keyed by their own text, so that
 *  the one that stays the same does not fade, each box taking its new width on a spring. */
export const NowPlayingTextChangeContext = createContext<"before" | "library" | "interrupt" | "separate">("interrupt");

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
  /** Its box's test id; with each line cross-fading on its own, theirs are `<id>-title` and
   *  `<id>-artist`. */
  readonly testID?: string;
}

//
// Style.
//

// Its lines and their places take a new text's width on the cross-fade's own spring when each
// line cross-fades on its own (`animated`: what is inside follows the curve of the box it is in),
// or at once.
const Frame = tiwi.view`
  relative

  ${{
    resize: {
      animated: `spring-settle`,
      instant: ``,
    },
  }}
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

// The text of one track, as first written here: a new track's comes in with a blur fade while the
// old one's leaves with one, where it stood.
const Block = tiwi.view`
  flex
  flex-col
  enter-fade
  exit-fade
  blur-fade
  duration-300
  ease-out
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
  const textChange = useContext(NowPlayingTextChangeContext);
  const h = lines === "one" ? 16 : 32;
  const dim = isDim ? "yes" : "no";
  const text = (t: NowPlayingTrack) =>
    lines === "one" ? (
      <Line role="none" style={{ max_w: maxWidth }}>
        <Fade horizontal role="none" style={{ max_w: Math.round(maxWidth * TITLE_SHARE) }}><LineTitle $dim={dim}>{t.title}</LineTitle></Fade>
        <Fade horizontal role="none" style={{ max_w: Math.round(maxWidth * (1 - TITLE_SHARE)) - 8 }}><LineArtist>{t.artist}</LineArtist></Fade>
      </Line>
    ) : (
      <Lines role="none">
        <Fade horizontal role="none" style={{ max_w: maxWidth }}><Title $dim={dim}>{t.title}</Title></Fade>
        <Fade horizontal role="none" style={{ max_w: maxWidth }}><Artist>{t.artist}</Artist></Fade>
      </Lines>
    );

  // Each line in its own CrossFade, keyed by its own text, the text's fade-truncating place inside
  // each of its layers rather than around the CrossFade: so that a place shrinking or widening on
  // the spring never cuts the leaving text or wipes the arriving one in at its moving edge, each
  // layer keeping its own width and its own fade while it crosses. The CrossFade's box, and what is
  // around it, take the new width on the spring (the owner, 2026-12-22: "when the title changes,
  // it's width changes instantly instead of animating", and "The text change move is still
  // glitchy").
  if (textChange === "separate" && !change) {
    const titleW = lines === "one" ? Math.round(maxWidth * TITLE_SHARE) : maxWidth;
    const artistW = lines === "one" ? Math.round(maxWidth * (1 - TITLE_SHARE)) - 8 : maxWidth;
    const title = (
      <CrossFade contentKey={track.title} duration={300} testID={testID && `${testID}-title`}>
        <Fade horizontal role="none" style={{ max_w: titleW }}>
          {lines === "one" ? <LineTitle $dim={dim}>{track.title}</LineTitle> : <Title $dim={dim}>{track.title}</Title>}
        </Fade>
      </CrossFade>
    );
    const artist = (
      <CrossFade contentKey={track.artist} duration={300} testID={testID && `${testID}-artist`}>
        <Fade horizontal role="none" style={{ max_w: artistW }}>
          {lines === "one" ? <LineArtist>{track.artist}</LineArtist> : <Artist>{track.artist}</Artist>}
        </Fade>
      </CrossFade>
    );
    return (
      <Frame role="none" $resize="animated" style={{ h }} testID={testID}>
        {lines === "one" ? (
          <Line role="none" style={{ max_w: maxWidth }}>{title}{artist}</Line>
        ) : (
          <Lines role="none">{title}{artist}</Lines>
        )}
      </Frame>
    );
  }

  if (change) {
    const { from, at } = change;
    return (
      <Frame role="none" $resize="instant" style={{ h }}>
        <Layer role="none" style={{ opacity: at, blur: 3 * (1 - at) }}>{text(track)}</Layer>
        <Layer role="none" style={{ abs: [0, 0], opacity: 1 - at, blur: 3 * at }}>{text(from)}</Layer>
      </Frame>
    );
  }

  return (
    <Frame role="none" $resize="instant" style={{ h }}>
      {textChange !== "before" ? (
        <CrossFade contentKey={track.id} duration={300} resize="instant" whileChanging={textChange === "interrupt" ? "interrupt" : "wait"}>
          {text(track)}
        </CrossFade>
      ) : (
        <Block key={track.id} role="none">{text(track)}</Block>
      )}
    </Frame>
  );
};
