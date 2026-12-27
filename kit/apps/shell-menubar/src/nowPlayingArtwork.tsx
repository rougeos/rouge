// The artwork in the now-playing item and panel (T555, step 3): a square with continuous corners a
// fifth of its side. Until a player's own picture is shown, and where a track has none, it is a
// gradient of two colors picked by a hash of the title and the artist (the owner, 2026-12-23:
// "let's keep the color gradients we had before, generated from a hash of the song name or
// something"), so a song has the same one each time. When it changes it flips over on its vertical
// axis, as the prototype's (T313; the owner, 2026-12-21: "the flip should only be when the art
// changes"): the old one turns away to its edge, and the new one turns in from the other side,
// each half 160 ms on an ease with no bounce. Two songs in a row on the same colors do not flip.
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { instantly } from "@rouge-kit/react";
import type { NowPlayingCover } from "./nowPlaying.ts";

//
// Constants.
//

/** Each half of the flip, in milliseconds. */
const HALF_MS = 160;

const SIZES = { 16: "small", 18: "medium", 40: "large" } as const;

//
// Props.
//

interface NowPlayingArtworkProps {
  /** The colors of the track's gradient. */
  readonly cover: NowPlayingCover;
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

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { cover, size } = props;
  const $size = SIZES[size];

  // Turn the old one away to its edge, swap it for the new one turned to the other edge at once,
  // then turn that one in.
  const [shown, setShown] = useState(cover);
  const [angle, setAngle] = useState(0);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  useEffect(() => {
    timers.current.forEach(clearTimeout);
    if (cover === shown) {
      setAngle(0);
      return;
    }
    setAngle(90);
    timers.current = [
      setTimeout(() => {
        instantly(() => {
          setShown(cover);
          setAngle(-90);
        });
        timers.current = [setTimeout(() => setAngle(0), 16)];
      }, HALF_MS),
    ];
  }, [cover]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);

  return (
    <Frame role="none" $size={$size}>
      <Art role="none" $size={$size} $cover={shown} style={{ rotateY: angle, perspective: size * 4 }} />
    </Frame>
  );
};
