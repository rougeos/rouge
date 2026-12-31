// The artwork in the now-playing item and panel (T555, step 3; T677): a square with continuous
// corners a fifth of its side, holding the song's own picture. Until that has come, and where a
// song has none, it is a gradient of two colors picked by a hash of the title and the artist (the
// owner, 2026-12-23: "let's keep the color gradients we had before, generated from a hash of the
// song name or something"), so a song has the same one each time.
//
// When what it shows changes it flips over on its vertical axis, as the prototype's (T313; the
// owner, 2026-12-21: "the flip should only be when the art changes"): the old one turns away to its
// edge, and the new one turns in from the other side, each half 160 ms on an ease with no bounce.
// With motion reduced it fades out and in instead. The same picture, or the same colors with none,
// does not flip.
//
// A song's picture comes after the song. So that a song turns it once and not twice, what is shown
// stays for NOW_PLAYING_HOLD_MS at most: a picture that comes in that time is what turns in. If none
// has, the song's colors turn in, and the picture turns in when it comes. Another player's art is
// never held: it turns at once.
//
// The picture is drawn for the pixels of its place (nowPlayingPicture.ts). It says nothing to a
// screen reader.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { decodedImage, Image, instantly, useDisplayScale, useIsMotionReduced } from "@rouge-kit/react";
import { NOW_PLAYING_HOLD_MS, type NowPlaying, type NowPlayingCover } from "./nowPlaying.ts";
import { pictureAt } from "./nowPlayingPicture.ts";

//
// Types.
//

/** What the square shows: whose song, its colors and its picture. */
type Face = Pick<NowPlaying, "player" | "track" | "picture"> & { readonly cover: NowPlayingCover };

/** At rest; turned away to its edge; the new one at the other edge; turning in. */
type Turn = "rest" | "away" | "edge" | "in";

//
// Constants.
//

/** Each half of the flip, in milliseconds. */
const HALF_MS = 160;

/** Where the square stands in each part of its turn, in degrees. */
const ANGLES: Readonly<Record<Turn, number>> = { rest: 0, away: 90, edge: -90, in: 0 };

const SIZES = { 16: "small", 18: "medium", 40: "large" } as const;

//
// Props.
//

interface NowPlayingArtworkProps {
  /** The colors of the track's gradient. */
  readonly cover: NowPlayingCover;
  /** The song shown, its player and its picture. */
  readonly song: Pick<NowPlaying, "player" | "track" | "picture">;
  /** Its side, in points: 16 in the bar, 18 beside a camera housing and under it, 40 in the panel. */
  readonly size: keyof typeof SIZES;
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
      medium: `
        w-[18px]
        h-[18px]
      `,
      large: `
        w-10
        h-10
      `,
    },
  }}
`;

const Art = tiwi.view`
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
      medium: "rounded-[4px]",
      large: "rounded-[8px]",
    },
    cover: {
      ember: `
        from-[#d9774a]
        to-[#6b2f4f]
      `,
      harbor: `
        from-[#3a6fb0]
        to-[#1d2a4a]
      `,
      orchard: `
        from-[#8fb35a]
        to-[#2f5a4b]
      `,
      rose: `
        from-[#d8688c]
        to-[#5a2a5c]
      `,
      amber: `
        from-[#dba545]
        to-[#7a3b2c]
      `,
      lagoon: `
        from-[#3fa79b]
        to-[#1c3f5a]
      `,
      iris: `
        from-[#8a74cf]
        to-[#33285e]
      `,
      brick: `
        from-[#c9574f]
        to-[#4a2436]
      `,
      moss: `
        from-[#a9a44c]
        to-[#3d4a2c]
      `,
      sky: `
        from-[#6aa6d6]
        to-[#3b3f7d]
      `,
      plum: `
        from-[#b065b8]
        to-[#3b2453]
      `,
      slate: `
        from-[#7f93a8]
        to-[#2c3646]
      `,
    },
  }}
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
  corner-continuous
  transition
  duration-150
  ease-in-out

  ${{
    size: {
      small: "rounded-[3px]",
      medium: "rounded-[4px]",
      large: "rounded-[8px]",
    },
  }}
`;

//
// Functions.
//

/** Whether two faces look the same. */
const isAlike = (a: Face, b: Face) => a.picture === b.picture && (a.picture !== undefined || a.cover === b.cover);

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { cover, song, size } = props;
  const { player, track, picture } = song;
  const $size = SIZES[size];
  const scale = useDisplayScale();
  const isMotionReduced = useIsMotionReduced();

  const [face, setFace] = useState<Face>({ player, track, picture, cover });
  const [turn, setTurn] = useState<Turn>("rest");
  // What it is to show by now, for the middle of a turn.
  const latest = useRef(face);
  latest.current = { player, track, picture, cover };
  // Since when what is shown has not been what is wanted, so that songs skipped quickly do not
  // start the wait again each.
  const heldSince = useRef<number | undefined>(undefined);

  // At rest: what has changed starts a turn, at once for a picture or another player, after the
  // wait for a song whose picture has not come.
  useEffect(() => {
    const next = latest.current;
    if (turn !== "rest") {
      return undefined;
    }
    if (isAlike(face, next)) {
      heldSince.current = undefined;
      if (face.player !== next.player || face.track !== next.track) {
        setFace(next);
      }
      return undefined;
    }
    const since = (heldSince.current ??= performance.now());
    const isWaiting = next.picture === undefined && next.player === face.player;
    const wait = isWaiting ? Math.max(0, since + NOW_PLAYING_HOLD_MS - performance.now()) : 0;
    const timer = setTimeout(() => {
      heldSince.current = undefined;
      setTurn("away");
    }, wait);
    return () => clearTimeout(timer);
  }, [player, track, picture, cover, face, turn]);

  // The turn's own steps; the new face is taken at its edge, where nothing of it is seen.
  useEffect(() => {
    if (turn === "rest") {
      return undefined;
    }
    const step = () => {
      if (turn === "away") {
        instantly(() => {
          setFace(latest.current);
          setTurn("edge");
        });
      } else {
        setTurn(turn === "edge" ? "in" : "rest");
      }
    };
    const timer = setTimeout(step, turn === "edge" ? 16 : HALF_MS);
    return () => clearTimeout(timer);
  }, [turn]);

  // Made for the place's own pixels, once. Pixels that are refused show the colors.
  const side = Math.ceil(size * scale);
  const image = useMemo(() => {
    const made = face.picture && decodedImage(pictureAt(face.picture, side));
    return made?.kind === "decoded" ? { pixels: made.image } : undefined;
  }, [face.picture, side]);
  const style = isMotionReduced
    ? { opacity: turn === "away" || turn === "edge" ? 0 : 1 }
    : { rotateY: ANGLES[turn], perspective: size * 4 };

  return (
    <Frame role="none" $size={$size}>
      {image === undefined ? (
        <Art role="none" $size={$size} $cover={face.cover} style={style} />
      ) : (
        <Picture source={image} fit="cover" isDecorative $size={$size} style={style} />
      )}
    </Frame>
  );
};
