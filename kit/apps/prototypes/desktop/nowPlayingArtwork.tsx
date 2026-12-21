// A track's artwork in the now-playing indicator (T313): made up, two plain colors in a gradient,
// a square with continuous corners a fifth of its side. When the track changes the new artwork
// comes in with a blur fade over the old one, which leaves the same way.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { strings } from "./strings.ts";
import type { NowPlayingTrack } from "./nowPlaying.ts";

//
// Props.
//

interface NowPlayingArtworkProps {
  readonly track: NowPlayingTrack;
  /** Its side, in points. */
  readonly size: number;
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
  enter-fade
  exit-fade
  blur-fade
  duration-300
  ease-out
`;

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { track, size } = props;

  return (
    <Frame role="none" style={{ w: size, h: size }}>
      <Art
        key={track.id}
        role="image"
        aria-label={strings.nowPlaying.artwork(track.album)}
        style={{ abs: [0, 0], w: size, h: size, radius: Math.round(size / 5), grad: { a: 135, s: [[0, track.colors[0]], [1, track.colors[1]]] } }}
      />
    </Frame>
  );
};
