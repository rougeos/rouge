// The title and the artist of what is playing (T555, step 3; the prototype's NowPlayingTitle,
// T313, T194), on one line (the title, then the artist in the quieter ink) or two (the title over
// the artist), on black. A text too long for its place fades out at its end (the owner,
// 2026-12-21: "we need to fade-truncate the end of the title/band name if too long"). The title
// and the artist each cross-fade on their own with the library's CrossFade, keyed by their own
// text, so that the one that stays does not fade, each box taking its new width on the spring
// (the owner, 2026-12-22: "Could we maybe have the title and artist as two different
// crossblurfade so that they don't animate when one doens't change?").
//
// With no artist (a player that names none), the title alone: on one line as wide as it is, on two
// centered in the two lines' height. A layout the owner has not seen: judged in the design round.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, CrossFade, Row } from "@rouge-kit/components";

//
// Constants.
//

/** The share of a one-line place the title may take when the artist needs the rest. */
const TITLE_SHARE = 0.62;

//
// Props.
//

interface NowPlayingTitleProps {
  readonly title: string;
  readonly artist: string | undefined;
  /** One line, or the title over the artist. */
  readonly lines: "one" | "two";
  /** The widest it is drawn; a longer text fades out at its end. */
  readonly maxWidth: number;
  /** Paused: the title in the quieter ink. */
  readonly isDim: boolean;
  readonly testID: string;
}

//
// Style.
//

// Takes a new text's width on the cross-fade's own spring (what is inside follows the curve of the
// box it is in).
const Frame = tiwi.view`
  relative
  spring-settle
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

const Lines = tiwi(Column)`
  justify-center
  h-8
`;

// A text's place: as wide as the text up to its widest, the text's end fading out over 16 pt when
// it does not fit: the whole fade as soon as it is cut by a point (the fade's default grows over
// the last 96 pt still hidden, so a title a few points too long read as cut, not faded), and 16 pt
// however narrow the place (not the default 12% of it).
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-[100%]
  scroll-fade-e-4
  scroll-fade-min-0
  scroll-fade-reveal-e-[1px]
`;

const Title = tiwi.text`
  shrink-0
  text-[13px]
  leading-4

  ${{
    weight: {
      line: `font-medium`,
      lines: `font-semibold`,
    },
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

  ${{
    ink: {
      line: `text-white/45`,
      lines: `text-white/55`,
    },
  }}
`;

//
// Component.
//

export const NowPlayingTitle: FC<NowPlayingTitleProps> = props => {
  const { title, artist, lines, maxWidth, isDim, testID } = props;
  const look = lines === "one" ? "line" : "lines";
  const titleW = lines === "one" && artist !== undefined ? Math.round(maxWidth * TITLE_SHARE) : maxWidth;
  const artistW = lines === "one" ? Math.round(maxWidth * (1 - TITLE_SHARE)) - 8 : maxWidth;
  const titleText = (
    <CrossFade contentKey={title} duration={300} testID={`${testID}-title`}>
      <Fade horizontal role="none" style={{ max_w: titleW }}>
        <Title $weight={look} $dim={isDim ? "yes" : "no"}>{title}</Title>
      </Fade>
    </CrossFade>
  );
  const artistText =
    artist === undefined ? null : (
      <CrossFade contentKey={artist} duration={300} testID={`${testID}-artist`}>
        <Fade horizontal role="none" style={{ max_w: artistW }}>
          <Artist $ink={look}>{artist}</Artist>
        </Fade>
      </CrossFade>
    );

  return (
    <Frame role="none" style={{ h: lines === "one" ? 16 : 32 }} testID={testID}>
      {lines === "one" ? (
        <Line role="none" style={{ max_w: maxWidth }}>
          {titleText}
          {artistText}
        </Line>
      ) : (
        <Lines role="none">
          {titleText}
          {artistText}
        </Lines>
      )}
    </Frame>
  );
};
