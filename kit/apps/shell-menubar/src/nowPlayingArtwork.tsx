// The artwork in the now-playing item and panel (T555, step 3; T677): a square with continuous
// corners a fifth of its side, holding the song's own picture. Until that has come, and where a
// song has none, it is a gradient of two colors picked by a hash of the title and the artist (the
// owner, 2026-12-23: "let's keep the color gradients we had before, generated from a hash of the
// song name or something"), so a song has the same one each time.
//
// When what it shows changes it flips over on its vertical axis, as the prototype's (T313; the
// owner, 2026-12-21: "the flip should only be when the art changes"): the old one turns away to its
// edge, and the new one turns in from the other side, each half 160 ms on an ease with no bounce.
//
// A song's picture comes after the song. So that a song turns it once and not twice, the last one
// stays for a moment (NOW_PLAYING_HOLD_MS): a picture that comes in that time is what turns in. If
// none has, the gradient turns in, and the picture fades in over it when it comes. Two songs in a
// row with the same picture, or on the same colors, do not flip.
import { createContext, useContext, useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Image, instantly, type ImageSource } from "@rouge-kit/react";
import { NOW_PLAYING_HOLD_MS, type NowPlayingCover } from "./nowPlaying.ts";

//
// Types.
//

/** What the square shows. */
interface Face {
  readonly song: number;
  readonly cover: NowPlayingCover;
  readonly picture: ImageSource | undefined;
}

/** At rest; turned away to its edge; the new one at the other edge; turning in. */
type Turn = "rest" | "away" | "edge" | "in";

//
// Constants.
//

/** Each half of the flip, in milliseconds. */
const HALF_MS = 160;

/** How long the gradient stays under a picture that fades in over it. */
const FADE_MS = 200;

/** Where the square stands in each part of its turn, in degrees. */
const ANGLES: Readonly<Record<Turn, number>> = { rest: 0, away: 90, edge: -90, in: 0 };

/** The time the last picture stays, for the canvas's trial of it only. */
export const NowPlayingHold = createContext(NOW_PLAYING_HOLD_MS);

//
// Props.
//

interface NowPlayingArtworkProps {
  /** The song's number. */
  readonly song: number;
  /** The colors of the song's gradient. */
  readonly cover: NowPlayingCover;
  readonly picture: ImageSource | undefined;
  /** Its side, in points: 16 in the bar, 40 in the panel. */
  readonly size: 16 | 40;
}

//
// Style.
//

const Frame = tiwi.view`
  relative
  shrink-0

  ${{
    size: {
      small: `
        w-4
        h-4
      `,
      large: `
        w-10
        h-10
      `,
    },
  }}
`;

const Gradient = tiwi.view`
  absolute
  inset-0
  corner-continuous
  bg-linear-to-br
  transition
  duration-150
  ease-in-out

  ${{
    size: {
      small: "rounded-[3px]",
      large: "rounded-[8px]",
    },
    cover: {
      ember: "from-[#d9774a] to-[#6b2f4f]",
      harbor: "from-[#3a6fb0] to-[#1d2a4a]",
      orchard: "from-[#8fb35a] to-[#2f5a4b]",
      rose: "from-[#d8688c] to-[#5a2a5c]",
      amber: "from-[#dba545] to-[#7a3b2c]",
      lagoon: "from-[#3fa79b] to-[#1c3f5a]",
      iris: "from-[#8a74cf] to-[#33285e]",
      brick: "from-[#c9574f] to-[#4a2436]",
      moss: "from-[#a9a44c] to-[#3d4a2c]",
      sky: "from-[#6aa6d6] to-[#3b3f7d]",
      plum: "from-[#b065b8] to-[#3b2453]",
      slate: "from-[#7f93a8] to-[#2c3646]",
    },
  }}
`;

// Over the gradient while it comes.
const Picture = tiwi(Image)`
  absolute
  inset-0
  corner-continuous
  transition
  duration-150
  ease-in-out
  blur-fade

  ${{
    size: {
      small: "rounded-[3px]",
      large: "rounded-[8px]",
    },
    enter: {
      none: ``,
      fade: `enter-fade`,
    },
  }}
`;

//
// Functions.
//

/** Whether two faces look the same: the same picture, or the same colors with none. */
const isAlike = (a: Face, b: Face) => a.picture === b.picture && (a.picture !== undefined || a.cover === b.cover);

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { song, cover, picture, size } = props;
  const holdMs = useContext(NowPlayingHold);
  const $size = size === 16 ? "small" : "large";

  const [face, setFace] = useState<Face>({ song, cover, picture });
  const [isFadingIn, setIsFadingIn] = useState(false);
  const [turn, setTurn] = useState<Turn>("rest");
  // What it is to show by now, for the middle of a turn.
  const latest = useRef(face);
  latest.current = { song, cover, picture };

  // At rest: what has changed starts a turn, at once for a picture, after the hold for a gradient.
  useEffect(() => {
    const next = latest.current;
    if (turn !== "rest") {
      return;
    }
    if (isAlike(face, next)) {
      if (face.song !== next.song) {
        setFace(next);
      }
      return;
    }
    if (face.song === next.song && face.picture === undefined) {
      setIsFadingIn(true);
      setFace(next);
      return;
    }
    const timer = setTimeout(() => setTurn("away"), next.picture === undefined ? holdMs : 0);
    return () => clearTimeout(timer);
  }, [song, cover, picture, face, turn, holdMs]);

  // Once the picture is in, nothing is under it: the gradient's colors would show at its corners.
  useEffect(() => {
    if (!isFadingIn) {
      return;
    }
    const timer = setTimeout(() => setIsFadingIn(false), FADE_MS);
    return () => clearTimeout(timer);
  }, [isFadingIn]);

  // The turn's own steps; the new face is taken at its edge, where nothing of it is seen.
  useEffect(() => {
    if (turn === "rest") {
      return;
    }
    const next = () => {
      if (turn === "away") {
        instantly(() => {
          setIsFadingIn(false);
          setFace(latest.current);
          setTurn("edge");
        });
      } else {
        setTurn(turn === "edge" ? "in" : "rest");
      }
    };
    const timer = setTimeout(next, turn === "edge" ? 16 : HALF_MS);
    return () => clearTimeout(timer);
  }, [turn]);

  const isGradientShown = face.picture === undefined || isFadingIn || turn === "edge" || turn === "in";
  const style = { rotateY: ANGLES[turn], perspective: size * 4 };
  return (
    <Frame role="none" $size={$size}>
      {isGradientShown ? <Gradient role="none" $size={$size} $cover={face.cover} style={style} /> : null}
      {face.picture === undefined ? null : (
        <Picture source={face.picture} fit="cover" isDecorative $size={$size} $enter={isFadingIn ? "fade" : "none"} style={style} />
      )}
    </Frame>
  );
};
