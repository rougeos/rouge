// A person's picture, on the lock screen, at sign-in and in setup (T205, T2594): a disc of their color
// with their initials in white, and their picture over it once it can be drawn. While the picture loads,
// and when it cannot be drawn, the initials stay. A thin line runs along the inside of the edge, wider on
// a larger disc.
import { useState, type FC } from "react";
import { Icon, initialsOf } from "@rouge-kit/components";
import { user } from "@rouge-kit/icons";
import { Image, type ImageSource } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

/** The picture's diameter, its initials' size and their line (macOS's for the size, D98), in points. */
export interface AvatarMeasure {
  readonly d: number;
  readonly text: number;
  readonly line: number;
}

//
// Constants.
//

/** `color`, `#rrggbb`, 30% toward black: the foot of the disc. */
const foot = (color: string): string =>
  `#${[1, 3, 5].map(i => parseInt(color.slice(i, i + 2), 16)).map(v => Math.round(v - v * 0.3).toString(16).padStart(2, "0")).join("")}ff`;

/** What tells one picture from another: a new `source` object for the same picture is not another. */
const contentOf = (source: ImageSource | undefined) =>
  source && ("path" in source ? source.path : "bytes" in source ? source.bytes : source.pixels);

//
// Props.
//

interface AvatarProps {
  readonly name: string;
  /** `#rrggbb`. */
  readonly color: string;
  readonly size: AvatarMeasure;
  /** The person's own picture. Without one, the initials are what stands for them. */
  readonly picture?: ImageSource;
  /** It stands on a wallpaper (sign-in, lock), where the line is white in light too. */
  readonly isOnWallpaper?: boolean;
}

//
// Style.
//

const Disc = tiwi.view`
  relative
  flex
  items-center
  justify-center
  shrink-0
  rounded-full
`;

const Initials = tiwi.text`
  text-white
  font-semibold
`;

// For a name with no letter to draw.
const Nobody = tiwi.view`
  text-white
`;

const Picture = tiwi(Image)`
  absolute
  inset-0
  rounded-full
`;

// The line, over the initials or the picture: half a point below 56 points, 1 from there, 1.5 from 96,
// 2 from 128.
const Edge = tiwi.view`
  absolute
  inset-0
  rounded-full

  ${{
    width: {
      hair: `border-hairline`,
      one: `border`,
      oneHalf: `border-[1.5px]`,
      two: `border-2`,
    },
    ground: {
      wallpaper: `border-white/30`,
      screen: `
        border-black/10
        dark:border-white/30
      `,
    },
  }}
`;

//
// Component.
//

export const Avatar: FC<AvatarProps> = props => {
  const { name, color, size, picture, isOnWallpaper } = props;
  const initials = initialsOf(name);
  const content = contentOf(picture);
  // Each picture has an element of its own, so that one person's is never drawn for another while the
  // next is being read.
  const [held, setHeld] = useState({ content, turn: 0, isShown: false });
  if (held.content !== content) {
    setHeld({ content, turn: held.turn + 1, isShown: false });
  }
  const isShown = held.content === content && held.isShown;

  return (
    <Disc role="none" style={{ w: size.d, h: size.d, grad: isShown ? undefined : { a: 180, s: [[0, color], [1, foot(color)]] } }}>
      {isShown ? null : initials !== "" ? (
        <Initials role="none" style={{ size: size.text, lh: size.line }}>{initials}</Initials>
      ) : (
        <Nobody role="none"><Icon icon={user} size={size.d / 2} /></Nobody>
      )}
      {picture ? (
        <Picture key={held.turn} isDecorative source={picture} fit="cover" style={{ w: size.d, h: size.d }}
          onLoad={() => setHeld(now => ({ ...now, isShown: true }))}
          onError={() => setHeld(now => ({ ...now, isShown: false }))} />
      ) : null}
      <Edge role="none" $width={size.d >= 128 ? "two" : size.d >= 96 ? "oneHalf" : size.d >= 56 ? "one" : "hair"}
        $ground={isOnWallpaper ? "wallpaper" : "screen"} />
    </Disc>
  );
};
