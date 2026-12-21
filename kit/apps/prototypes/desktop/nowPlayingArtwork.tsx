// A track's artwork in the now-playing indicator (T313): made up, two plain colors in a gradient,
// a square with continuous corners a fifth of its side. When the track changes it flips over on
// its vertical axis, as a card turned over (the owner, 2026-12-21: "flip the album art like Apple
// does"), and only when the artwork changes ("the flip should only be when the art changes": the
// next song of the same album keeps it still): the old artwork turns away to its edge, and the
// new one turns in from the other side, each half 160 ms on an ease with no bounce, drawn with
// perspective. A picture can hold a moment of the flip (`flip`).
import { useEffect, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { instantly } from "@rouge-kit/react";
import { strings } from "./strings.ts";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Constants.
//

/** Each half of the flip, in milliseconds. */
const HALF_MS = 160;

//
// Props.
//

interface NowPlayingArtworkProps {
  readonly track: NowPlayingTrack;
  /** Its side, in points. */
  readonly size: number;
  /** A picture of the flip at a share of it (0 the old artwork flat, 1 the new one flat). */
  readonly flip?: { readonly from: NowPlayingTrack; readonly at: number };
}

//
// Style.
//

const Frame = tiwi.view`
  relative
  shrink-0
`;

const Art = tiwi.view`
  absolute
  corner-continuous
  transition
  duration-150
  ease-in-out
`;

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { track, size, flip } = props;
  const [shown, setShown] = useState(track);
  const [angle, setAngle] = useState(0);
  const timers = useRef<ReturnType<typeof setTimeout>[]>([]);
  useEffect(() => {
    if (flip || track.id === shown.id) return;
    // Another track with the same artwork (the same album): no flip.
    if (track.album === shown.album) {
      setShown(track);
      return;
    }
    timers.current.forEach(clearTimeout);
    // Turn the old one away to its edge, swap it for the new one turned to the other edge at
    // once, then turn that one in.
    setAngle(90);
    timers.current = [
      setTimeout(() => {
        instantly(() => {
          setShown(track);
          setAngle(-90);
        });
        timers.current.push(setTimeout(() => setAngle(0), 16));
      }, HALF_MS),
    ];
  }, [track, shown.id, flip]);
  useEffect(() => () => timers.current.forEach(clearTimeout), []);

  // A held moment: the first half turns the old one away, the second turns the new one in.
  const still = flip && flip.from.album !== track.album ? (flip.at < 0.5 ? { t: flip.from, a: 90 * flip.at * 2 } : { t: track, a: -90 * (1 - (flip.at - 0.5) * 2) }) : undefined;
  const t = still ? still.t : shown;
  const a = still ? still.a : angle;

  return (
    <Frame role="none" style={{ w: size, h: size }}>
      <Art
        role="image"
        aria-label={strings.nowPlaying.artwork(track.album)}
        style={{
          abs: [0, 0],
          w: size,
          h: size,
          radius: Math.round(size / 5),
          rotateY: a,
          perspective: size * 4,
          grad: { a: 135, s: [[0, t.colors[0]], [1, t.colors[1]]] },
        }}
      />
    </Frame>
  );
};
