// The artwork's place in the now-playing item and panel (T555, step 3). The bar shows no artwork
// in this step: it makes no network request and decodes no file a player names (the coordinator's
// ruling). So the place holds a plain square, its corners continuous at a fifth of its side as the
// prototype's artwork (T313), white at 12% on the black, with the icon set's disc in the quieter
// ink. It never changes, so it never flips. A look the owner has not seen: judged in the design
// round, beside the prototype's artwork ("Menu bar: now playing, real data").
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { disc } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";

//
// Props.
//

interface NowPlayingArtworkProps {
  /** Its side, in points: 16 in the bar, 40 in the panel. */
  readonly size: 16 | 40;
}

//
// Style.
//

const Square = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  bg-white/12
  text-white/50
  corner-continuous

  ${{
    size: {
      small: `
        w-4
        h-4
        rounded-[3px]
      `,
      large: `
        w-10
        h-10
        rounded-lg
      `,
    },
  }}
`;

//
// Component.
//

export const NowPlayingArtwork: FC<NowPlayingArtworkProps> = props => {
  const { size } = props;

  return (
    <Square role="none" $size={size === 16 ? "small" : "large"}>
      <Icon icon={disc} size={size === 16 ? 10 : 20} stroke={1.75} />
    </Square>
  );
};
