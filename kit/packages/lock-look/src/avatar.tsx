// A person's picture on the lock screen (T205): a disc of their color with their initials in white.
// The account card (D111) would give a real picture.
import type { FC } from "react";
import { Icon, initialsOf } from "@rouge-kit/components";
import { user } from "@rouge-kit/icons";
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

//
// Props.
//

interface AvatarProps {
  readonly name: string;
  /** `#rrggbb`. */
  readonly color: string;
  readonly size: AvatarMeasure;
}

//
// Style.
//

const Disc = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  rounded-full
  border-hairline
  border-white/30
`;

const Initials = tiwi.text`
  text-white
  font-semibold
`;

// For a name with no letter to draw.
const Nobody = tiwi.view`
  text-white
`;

//
// Component.
//

export const Avatar: FC<AvatarProps> = props => {
  const { name, color, size } = props;
  const initials = initialsOf(name);

  return (
    <Disc role="none" style={{ w: size.d, h: size.d, grad: { a: 180, s: [[0, color], [1, foot(color)]] } }}>
      {initials !== "" ? (
        <Initials role="none" style={{ size: size.text, lh: size.line }}>{initials}</Initials>
      ) : (
        <Nobody role="none"><Icon icon={user} size={size.d / 2} /></Nobody>
      )}
    </Disc>
  );
};

